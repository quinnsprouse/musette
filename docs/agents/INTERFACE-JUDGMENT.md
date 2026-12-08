# Interface judgment

Use this guide to choose what belongs on a screen, and [Design tokens](DESIGN-TOKENS.md) to style it.

Build the smallest complete screen for the task: its content, a title, and the actions people need. Every visible element must give information, offer an action, or supply context needed to act. Remove the rest, and leave empty space empty.

## Start from what the shell gives

Before adding a control, check what the sidebar, header, and menu bar already do. A screen from `cargo xtask new screen` has a back button in its title band and goes back on Escape. Don't add a second back control in its content.

A specific title can stand alone. The Workouts header has its title and Reload, with no subtitle. Add metadata only when it helps a person understand or act on the content. Use only facts the app knows. Don't add a subtitle, category label, status badge, or introduction by default. If the task asks for a summary, put it in the content once.

## Write copy that changes what a person does

- Leave out eyebrows, the small labels above a heading, along with taglines, slogans, motivational lines, and decorative badges. Let the theme and content supply personality.
- Don't narrate how the app works with copy like "Saved locally · No account needed". Show a technical limit only at the decision it affects. When Workouts can't read Zwift's folder, the message says where it looked and what to do before trying again.
- Reserve icons, pills, and dots for real state, categories, and actions. A friendly phrase doesn't need one.
- If the missing content isn't clear, name it in the empty state. Offer the next action: "No workouts yet" says how to get one into the folder and offers Look again. Don't restate the title or explain the button's label.
- Offer an action once, where it's needed. Repeat it only when the second place helps.
- Keep required labels, validation messages, accessible names, and any instruction that prevents a real mistake.

## Give each fact one place

Show each fact in one main place on a screen. Don't repeat a value at the same emphasis somewhere else.

## Use few styles

- Reuse the screen's type steps, weights, and colors. A new section doesn't need a new style.
- Style peers alike. Give card titles the same step and weight.
- Give one meaning one treatment. A workout that can't be counted down has the same words in its row and in the detail pane. Size and emphasis can follow the view: the reason is a cell in the table and a sentence in the pane.
- Let a page title or a focal number stand out when the difference shows the hierarchy.
- Set body text in `WEIGHT_REGULAR`. Emphasize a phrase only when it helps a person scan, and don't bold a number for being a number.
- Use spacing and grouping before introducing another size, weight, color, surface, or rule.
- Give each heading `.role("heading")` at any size, as on the chosen workout's name in its detail pane.

## Make widths and alignment deliberate

- Keep prose readable by limiting its width, as `ui::empty_state` caps its detail at `MESSAGE`. Short copy can end before the edge.
- Align related headings, text, and data to the same edges. Choose the container width and text width together.
- Never enlarge type or add filler to fill a box.
- Truncate text that can outgrow its slot, as table cells do.
- Keep text and controls readable at `MIN_WINDOW`. When a header runs out of room, drop labels before controls. A toolbar button can show only its icon below a width the screen names, and keep its accessible name. A search field shrinks with the header, down to `SEARCH_MIN`.

## Make a control look like what it does

- Show read-only values as text, as Settings shows the power zones' ranges. For a value a person can change, use the control from `ui/`.
- Give a static label no fill, hover, chevron or pointer.
- Make controls that do the same thing look and behave the same. When two views change one input, use one shared control.
- Disable a control only when it can't work now. While Workouts is reading the folder, Reload is disabled because a read is already under way. A choice that applies once a load succeeds, such as a filter, stays enabled while it fails.

## Finish by removing what adds nothing

Read every state's renders. For each subtitle, badge, explanation, footer line, and repeated label, name the information or action it provides. Delete it if you can't.
