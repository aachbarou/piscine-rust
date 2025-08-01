use std::{collections::HashMap, num::ParseFloatError};

pub struct Flag {
    short_hand: String,
    long_hand: String,
    desc: String,
}
impl Flag {
    pub fn opt_flag(name: &str, d: &str) -> Self {
        Self {
            short_hand: format!("-{}", &name[0..1]),
            long_hand: format!("--{}", name),
            desc: d.to_string(),
        }
    }
}
pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;
pub struct FlagsHandler {
    pub flags: HashMap<String, Callback>,
}
impl FlagsHandler {
    pub fn add_flag(&mut self, flag: Flag, func: Callback) {
        self.flags.insert(flag.long_hand, func);
        self.flags.insert(flag.short_hand, func);
    }
    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        let arg_a = argv[0];
        let arg_b = argv[1];
        let cllbk = match self.flags.get(input) {
            Some(funn) => funn,
            None => return Err("".to_string()),
        };
        match cllbk(arg_a, arg_b) {
            Ok(res) => Ok(res),
            Err(err) => Err(format!("{}", err)),
        }
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let num_a = a.parse::<f64>()?;
    let num_b = b.parse::<f64>()?;
    Ok((num_a / num_b).to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let num_a = a.parse::<f64>()?;
    let num_b = b.parse::<f64>()?;
    Ok((num_a % num_b).to_string())
}