use librtdbg::{agent::Agent, error::Error};
use rtdbg_proc_macro::rpc;

#[rpc]
fn rpc_set_faux_pid(pid: i64) -> String;

fn main() -> Result<(), Error> {
    let mut input_buffer = String::new();

    println!("Enter PID:");

    std::io::stdin().read_line(&mut input_buffer)?;

    let pid = input_buffer.trim().parse::<u32>()?;

    let agent = Agent::connect(pid)?;

    let script = agent.load_script(include_str!("../../../rhai_examples/hooking.rhai"))?;

    println!("{}", script.rpc_set_faux_pid(1000)?);

    Ok(())
}
