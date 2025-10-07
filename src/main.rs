use std::env;
#[derive(Debug)]
enum InputToken {
    ActionToken(ActionInput),
    TodoToken,
    NullToken,
}
impl From<ActionInput> for InputToken {
    fn from(value: ActionInput) -> Self {
        InputToken::ActionToken(value)
    }
}
#[derive(Debug)]
enum Action {
    List,
    Add,
    Delete,
    Edit,
}
#[derive(Debug)]
struct ActionInput {
    action: Action,
    input: String,
}
fn to_action_token(value: String) -> InputToken {
    let action = if "add".starts_with(&value) {
        Action::Add
    } else if "delete".starts_with(&value) {
        Action::Delete
    } else if "edit".starts_with(&value) {
        Action::Edit
    } else {
        return InputToken::NullToken;
    };
    return InputToken::ActionToken(ActionInput {
        action: action,
        input: value.clone(),
    });
}
fn arg_to_token(arg: (usize, String)) -> InputToken {
    dbg!(&arg);
    match arg {
        (0, value) => to_action_token(value),
        _ => InputToken::TodoToken,
    }
}
fn main() {
    println!("Hello, world!");
    let mut args: env::Args = env::args();
    let _program_name = args.next();
    let tokens: Vec<InputToken> = args.enumerate().map(arg_to_token).collect();
    dbg!(tokens);
}
