//! Creating a blockchain in Rust.

use pow_blockchain::{Chain, Transaction};

fn main() -> Result<(), &'static str> {
    // Start blockchain.
    let mut chain = Chain::start();
    // Grab genesis block.
    let genesis = chain.get_genesis_block();

    let trnxs1 = vec![
        Transaction::new("Alice".to_string(), "Bob".to_string(), 10f64),
        Transaction::new("John".to_string(), "Jane".to_string(), 3f64),
        Transaction::new("Bob".to_string(), "Charlie".to_string(), 1f64),
    ];
    let (block1, invalid_trnxs1) = match chain.add_block(&genesis, trnxs1) {
        Ok((block, invalid_trnxs)) => (block, invalid_trnxs),
        Err(e) => return Err(e),
    };

    let trnxs2 = vec![
        Transaction::new("E".to_string(), "F".to_string(), 1.2345f64),
        Transaction::new("G".to_string(), "H".to_string(), 4f64),
        Transaction::new("F".to_string(), "Charlie".to_string(), 0.25f64),
        Transaction::new("J".to_string(), "Manny".to_string(), 6.21f64),
        Transaction::new("K".to_string(), "Oak".to_string(), 3.20f64),
    ];
    let (block2, invalid_trnxs2) = chain.add_block(&block1, trnxs2).unwrap();

    let trnxs3 = vec![
        Transaction::new("Ben".to_string(), "Maurice".to_string(), 1.2345f64),
        Transaction::new("Bundo".to_string(), "Felicia".to_string(), 4f64),
        Transaction::new("Margaret".to_string(), "Roma".to_string(), 0.25f64),
        Transaction::new("BiggaHotel".to_string(), "Italiano".to_string(), 6.21f64),
        Transaction::new("NigeriaGov".to_string(), "DiaWork".to_string(), 0f64),
        Transaction::new("NigeriaGov".to_string(), "Maintenance".to_string(), 0f64),
    ];
    let (block3, invalid_trnxs3) = chain.add_block(&block2, trnxs3).unwrap();

    // Genesis block:
    println!("Genesis Block\nindex: {}", genesis.get_index());
    println!("previous_hash: {}", genesis.get_hex(true));
    println!("timestamp: {}", genesis.get_timestamp());
    println!("transactions: {:?}", genesis.get_transactions());
    println!("hash: {}", genesis.get_hex(false));
    println!("nonce: {}", genesis.get_nonce());

    // Block 1:
    println!("---\nBlock 1\nindex: {}", block1.get_index());
    println!("previous_hash: {}", block1.get_hex(true));
    println!("timestamp: {}", block1.get_timestamp());
    println!("transactions: {:?}", block1.get_transactions());
    println!("invalid transactions: {:?}", invalid_trnxs1);
    println!("hash: {}", block1.get_hex(false));
    println!("nonce: {}", block1.get_nonce());

    // Block 2:
    println!("---\nBlock 2\nindex: {}", block2.get_index());
    println!("previous_hash: {}", block2.get_hex(true));
    println!("timestamp: {}", block2.get_timestamp());
    println!("transactions: {:?}", block2.get_transactions());
    println!("invalid transactions: {:?}", invalid_trnxs2);
    println!("hash: {}", block2.get_hex(false));
    println!("nonce: {}", block2.get_nonce());

    // Block 3:
    println!("---\nBlock 3\nindex: {}", block3.get_index());
    println!("previous_hash: {}", block3.get_hex(true));
    println!("timestamp: {}", block3.get_timestamp());
    println!("transactions: {:?}", block3.get_transactions());
    println!("invalid transactions: {:?}", invalid_trnxs3);
    println!("hash: {}", block3.get_hex(false));
    println!("nonce: {}", block3.get_nonce());

    Ok(())
}
