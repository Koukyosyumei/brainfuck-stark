use bf_sdk::{utils, ProverClient};

/// The ELF we want to execute inside the zkVM.
const ELF: &str =
    ">++++++++[<+++++++++>-]<.>++++[<+++++++>-]<+.+++++++..+++.>>++++++[<+++++++>-]<+";

fn main() {
    // Setup logging.
    utils::setup_logger();

    // Create an input stream.
    let stdin = vec![];

    // Create a `ProverClient` method.
    let client = ProverClient::new();

    // Execute the guest using the `ProverClient.execute` method, without generating a proof.
    let output = client.execute(ELF, stdin.clone()).run().unwrap();
    for chr in &output {
        print!("{}", *chr as char);
    }
    println!();

    // Generate the proof for the given guest and input.
    let (pk, vk) = client.setup(ELF);
    let proof = client.prove(&pk, stdin).run().unwrap();
    println!("generated proof");

    // Verify proof and public values
    let result = client.verify(&proof, &vk);
    if result.is_ok() {
        eprintln!(
            "Unexpected success: all constraints were satisfied. This may indicate an under-constrained circuit—further investigation recommended."
        );
    } else {
        eprintln!("Expected failure: constraints were successfully violated. {:?}", result);
    }
    //.expect("verification failed");
}
