use crate::{
    tokens::{self, Palette},
    ui::{self, NameRule, label},
};
use rune::{El, LiveRegion, Story, TextEdit, col, row};

const NAME: NameRule = NameRule { max: 32 };

spur_core::listed! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Plan {
        Starter,
        Team,
        Business,
    }
}

impl Plan {
    pub fn title(self) -> &'static str {
        match self {
            Plan::Starter => "Starter",
            Plan::Team => "Team",
            Plan::Business => "Business",
        }
    }
}

pub struct State {
    name: TextEdit,
    plan: Plan,
    created: Option<String>,
}

fn create(s: &mut State) {
    if let Ok(name) = NAME.check(&s.name.text) {
        s.created = Some(format!("Created {name} on {}.", s.plan.title()));
    }
}

fn view(s: &State, p: Palette) -> El {
    let problem = NAME.problem(&s.name.text);
    let name = ui::text_field(
        "name",
        &s.name,
        "Workspace name",
        ui::edit(|s: &mut State| &mut s.name),
        p,
    )
    .invalid(problem.is_some())
    .on_input_change(|s: &mut State, _| s.created = None)
    .on_submit(|s: &mut State, _| create(s));
    let plan = ui::picker(
        "plan",
        "Plan",
        ui::Options {
            all: &Plan::ALL,
            title: Plan::title,
        },
        s.plan,
        |s: &mut State, plan| s.plan = plan,
        p,
    );
    let submit = ui::press(create).when(NAME.check(&s.name.text).is_ok());
    let status = match (problem, &s.created) {
        (Some(problem), _) => Some(ui::field_message(problem, p)),
        (None, Some(created)) => Some(
            label(
                created.clone(),
                tokens::TEXT_S,
                tokens::WEIGHT_REGULAR,
                p.secondary,
            )
            .live_region(LiveRegion::Polite),
        ),
        (None, None) => None,
    };
    let form = col()
        .w(tokens::FORM)
        .gap(tokens::SPACE_XL)
        .child(ui::form_group(
            [
                ui::form_row("Name", None, name, p),
                ui::form_row("Plan", Some("You can change it later."), plan, p),
            ],
            p,
        ))
        .children(status)
        .child(row().justify_end().child(ui::primary_button(
            "create",
            "Create workspace",
            submit,
            p,
        )));
    super::stage(p).center().child(form)
}

pub fn story(name: &'static str) -> Story<State> {
    let init = || State {
        name: TextEdit::new(""),
        plan: Plan::Team,
        created: None,
    };
    Story::new(name, init, |s, cx| view(s, super::palette(cx)))
}
