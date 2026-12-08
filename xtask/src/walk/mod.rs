use crate::api::app::{HANDLER_CALLS, LOG, ROW_CALLS};
use crate::api::rune::{HANDLER_PREFIX, ROW_METHOD};
use crate::graph::Graph;
use crate::layout::Place;
use crate::rule::{Code, Context};
use syn::{Expr, Macro, spanned::Spanned, visit::Visit};

mod imports;
mod node;

pub(crate) use imports::imports;
pub(crate) use node::{
    Node, callee, ends, last, macro_arguments, mentions, named, segments, starts,
};

fn is_handler_call(path: &syn::Path) -> bool {
    named(path, &HANDLER_CALLS)
}

fn is_handler_method(method: &syn::Ident) -> bool {
    let name = method.to_string();
    name.starts_with(HANDLER_PREFIX) || HANDLER_CALLS.contains(&name.as_str())
}

struct Walker<'w, F> {
    graph: &'w Graph,
    cx: Context<'w>,
    each: F,
}

impl<'w, F: FnMut(&Node<'_>, &Context<'_>)> Walker<'w, F> {
    fn emit(&mut self, node: &Node<'_>) {
        (self.each)(node, &self.cx);
    }

    fn scoped(&mut self, change: impl FnOnce(&mut Context<'w>), visit: impl FnOnce(&mut Self)) {
        let saved = self.cx.clone();
        change(&mut self.cx);
        visit(self);
        self.cx = saved;
    }

    fn function(&mut self, name: &syn::Ident, visit: impl FnOnce(&mut Self)) {
        let function = name.to_string();
        let code = if self.graph.view(&function) {
            Code::View
        } else {
            Code::Plain
        };
        let rows = self.graph.rows(&function);
        self.scoped(
            |cx| {
                cx.function = Some(function);
                cx.code = code;
                cx.rows = rows;
            },
            visit,
        );
    }

    fn rows<'e>(&mut self, args: impl Iterator<Item = &'e Expr>) {
        self.scoped(
            |cx| cx.rows = true,
            |walker| args.for_each(|arg| walker.visit_expr(arg)),
        );
    }

    // why: only a closure handed to a handler call runs on an event; its other arguments, such as the name a picker shows, are built with the view.
    fn handlers<'e>(&mut self, args: impl Iterator<Item = &'e Expr>) {
        for arg in args {
            let Expr::Closure(closure) = arg else {
                self.visit_expr(arg);
                continue;
            };
            self.emit(&Node::Handler(closure));
            self.scoped(
                |cx| cx.code = Code::Handler,
                |walker| walker.visit_expr_closure(closure),
            );
        }
    }

    fn macro_body(&mut self, mac: &Macro, logged: bool) {
        self.emit(&Node::Macro { mac, logged });
        let expressions = macro_arguments(mac);
        for expression in &expressions {
            self.visit_expr(expression);
        }
        if expressions.is_empty() {
            for item in node::macro_items(mac) {
                self.visit_item(&item);
            }
        }
        syn::visit::visit_macro(self, mac);
    }

    fn logged(&mut self, call: &syn::ExprCall) {
        self.visit_expr(&call.func);
        for argument in &call.args {
            let inner = if let Expr::Reference(reference) = argument {
                reference.expr.as_ref()
            } else {
                argument
            };
            if let Expr::Macro(logged) = inner {
                self.macro_body(&logged.mac, true);
            } else {
                self.visit_expr(argument);
            }
        }
    }
}

impl<'ast, F: FnMut(&Node<'_>, &Context<'_>)> Visit<'ast> for Walker<'_, F> {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.emit(&Node::Function {
            signature: &function.sig,
            attrs: &function.attrs,
            block: &function.block,
        });
        self.function(&function.sig.ident, |walker| {
            syn::visit::visit_item_fn(walker, function);
        });
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        self.emit(&Node::Function {
            signature: &function.sig,
            attrs: &function.attrs,
            block: &function.block,
        });
        self.function(&function.sig.ident, |walker| {
            syn::visit::visit_impl_item_fn(walker, function);
        });
    }

    fn visit_trait_item_fn(&mut self, function: &'ast syn::TraitItemFn) {
        if let Some(block) = &function.default {
            self.emit(&Node::Function {
                signature: &function.sig,
                attrs: &function.attrs,
                block,
            });
        }
        self.function(&function.sig.ident, |walker| {
            syn::visit::visit_trait_item_fn(walker, function);
        });
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.scoped(
            |cx| cx.constant = true,
            |walker| syn::visit::visit_item_const(walker, item),
        );
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut found = Vec::new();
        imports(&[], &item.tree, &mut found);
        for import in &found {
            self.emit(&Node::Import {
                path: &import.path,
                alias: import.alias.as_ref(),
                glob: import.glob,
                span: import.span,
            });
        }
        syn::visit::visit_item_use(self, item);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.emit(&Node::Path(&segments(path), path.span()));
        syn::visit::visit_path(self, path);
    }

    fn visit_expr_path(&mut self, expression: &'ast syn::ExprPath) {
        self.emit(&Node::ExprPath(expression));
        syn::visit::visit_expr_path(self, expression);
    }

    fn visit_expr_field(&mut self, expression: &'ast syn::ExprField) {
        self.emit(&Node::Field(expression));
        syn::visit::visit_expr_field(self, expression);
    }

    fn visit_expr_struct(&mut self, expression: &'ast syn::ExprStruct) {
        self.emit(&Node::Struct(expression));
        syn::visit::visit_expr_struct(self, expression);
    }

    fn visit_lit_float(&mut self, literal: &'ast syn::LitFloat) {
        self.emit(&Node::Float(literal));
    }

    fn visit_lit_int(&mut self, literal: &'ast syn::LitInt) {
        self.emit(&Node::Int(literal));
    }

    fn visit_expr_cast(&mut self, cast: &'ast syn::ExprCast) {
        self.emit(&Node::Cast(cast));
        syn::visit::visit_expr_cast(self, cast);
    }

    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        self.emit(&Node::Attribute(attribute));
        syn::visit::visit_attribute(self, attribute);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        self.emit(&Node::Call(call));
        let Some(path) = callee(call) else {
            return syn::visit::visit_expr_call(self, call);
        };
        if ends(&segments(path), &LOG) {
            return self.logged(call);
        }
        if is_handler_call(path) {
            self.visit_expr(&call.func);
            return self.handlers(call.args.iter());
        }
        if named(path, &ROW_CALLS) {
            self.visit_expr(&call.func);
            return self.rows(call.args.iter());
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.emit(&Node::MethodCall(call));
        if is_handler_method(&call.method) {
            self.visit_expr(&call.receiver);
            return self.handlers(call.args.iter());
        }
        if call.method == ROW_METHOD {
            self.visit_expr(&call.receiver);
            return self.rows(call.args.iter());
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        self.macro_body(mac, false);
    }
}

pub(crate) fn file(
    file: &syn::File,
    place: &Place<'_>,
    graph: &Graph,
    each: impl FnMut(&Node<'_>, &Context<'_>),
) {
    Walker {
        graph,
        cx: Context::file(place),
        each,
    }
    .visit_file(file);
}

pub(crate) fn any(
    block: &syn::Block,
    place: &Place<'_>,
    matches: impl Fn(&Node<'_>) -> bool,
) -> bool {
    let mut found = false;
    Walker {
        graph: &Graph::default(),
        cx: Context::file(place),
        each: |node: &Node<'_>, _: &Context<'_>| found = found || matches(node),
    }
    .visit_block(block);
    found
}
