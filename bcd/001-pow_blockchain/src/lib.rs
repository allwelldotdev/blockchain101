use chrono::DateTime;
use hex;
use rand::Rng;
use sha2::{Digest, Sha256};
use std::{
    marker::PhantomData,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

#[derive(Debug)]
pub struct Block<'a> {
    index: Uuid,
    previous_hash: &'a [u8; 32], // 32 bytes - 64 digit hex.
    timestamp: u64,              // In EPOCH seconds.
    transactions: Rc<Vec<Transaction>>,
    hash: [u8; 32],
    nonce: u64,
}

impl<'a> Block<'a> {
    /// Create new block.
    ///
    /// `prev`: Previous block. `trnxs`: Transactions.
    pub fn new(prev: &'a Block, trnxs: Rc<Vec<Transaction>>) -> Self {
        let block = Block {
            index: Uuid::new_v4(),
            previous_hash: &prev.hash,
            timestamp: create_timestamp(),
            transactions: trnxs,
            hash: [const { 0 }; 32],
            nonce: rand::rng().random(),
        };
        let hash = block.calculate_hash();

        Block { hash, ..block }
    }

    /// Calculate block hash from block data.
    fn calculate_hash(&self) -> [u8; 32] {
        // Stringify block data.
        let index_string = self.index.to_string();
        let previous_hash_string = self.get_hex(true);
        let timestamp_string = self.timestamp.to_string();
        let transactions_string = format!("{:?}", self.transactions);
        let nonce_string = self.nonce.to_string();

        let data = [
            index_string,
            previous_hash_string,
            timestamp_string,
            transactions_string,
            nonce_string,
        ]
        .concat();

        // Hash block data.
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());

        // Return block hash.
        hasher.finalize().into()
    }

    /// Return current or previous block hash hex digest.
    pub fn get_hex(&self, prev: bool) -> String {
        match prev {
            true => format!("{}", hex::encode(self.previous_hash)),
            false => format!("{}", hex::encode(self.hash)),
        }
    }

    /// Return block index value.
    pub fn get_index(&self) -> String {
        self.index.to_string()
    }

    /// Return block timestamp.
    pub fn get_timestamp(&self) -> String {
        DateTime::from_timestamp(self.timestamp as i64, 0)
            .expect("invalid timestamp")
            .to_string()
    }

    pub fn get_nonce(&self) -> u64 {
        self.nonce
    }

    pub fn get_transactions(&self) -> &[Transaction] {
        &self.transactions
    }
}

#[allow(unused)]
#[derive(Debug, Clone)]
pub struct Transaction {
    sender: String,
    receiver: String,
    amount: f64,
    is_valid: bool,
}

impl Transaction {
    /// Creat a transaction.
    pub fn new(sender: String, receiver: String, amount: f64) -> Self {
        // Is valid transaction.
        let mut is_valid = true;
        if !(amount > 0f64) {
            is_valid = false;
        }

        Transaction {
            sender,
            receiver,
            amount,
            is_valid,
        }
    }
}

fn create_genesis_block() -> Block<'static> {
    const PREVIOUS_HASH: [u8; 32] = [const { 0 }; 32];

    let transactions = Rc::new(vec![Transaction {
        sender: "genesis".to_string(),
        receiver: "genesis".to_string(),
        amount: 0.,
        is_valid: true,
    }]);

    let block = Block {
        index: Uuid::new_v4(),
        previous_hash: &PREVIOUS_HASH,
        timestamp: create_timestamp(),
        transactions,
        hash: [const { 0 }; 32],
        nonce: rand::rng().random(),
    };

    Block {
        hash: block.calculate_hash(),
        ..block
    }
}

/// Proof of Work function.
///
/// `prev`: Previous block. `trnxs`: Transactions.
fn pow<'a, 'b>(prev: &'a Block<'b>, trnxs: &Rc<Vec<Transaction>>) -> Block<'a> {
    let mut nonce: u64 = rand::rng().random();
    loop {
        let block = Block {
            index: Uuid::new_v4(),
            previous_hash: &prev.hash,
            timestamp: create_timestamp(),
            // Placeholder hash; not used in calculate_hash() method.
            hash: [const { 0 }; 32],
            transactions: Rc::clone(trnxs),
            nonce,
        };
        let hash = block.calculate_hash();
        let block = Block { hash, ..block };
        if block.hash[..2] == [0, 0] {
            return block;
        }
        nonce = rand::rng().random();
    }
}

fn create_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("`earlier` is later than `self`")
        .as_secs()
}

// Creating Blockchain type. Using typestate to enforce chain state.
pub struct Inactive;
pub struct Active;

pub struct Chain<'a, S> {
    chain: Vec<Rc<Block<'a>>>,
    _state: PhantomData<S>,
}

// Manually implement Debug to elide `_phantom` field in `Chain`.
impl<'a, S> std::fmt::Debug for Chain<'a, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Chain").field("data", &self.chain).finish()
    }
}

impl<'a> Chain<'a, Inactive> {
    pub fn start() -> Chain<'a, Active> {
        Chain {
            chain: vec![Rc::new(create_genesis_block())],
            _state: PhantomData,
        }
    }
}

impl<'a> Chain<'a, Active> {
    pub fn get_genesis_block(&self) -> Rc<Block<'a>> {
        Rc::clone(&self.chain[0])
    }

    pub fn add_block<'b>(
        &mut self,
        prev: &'b Block<'a>,
        trnxs: Vec<Transaction>,
    ) -> Result<(Rc<Block<'b>>, Option<Vec<Transaction>>), &'static str>
    where
        'b: 'a,
    {
        let mut valid_trnxs = Vec::with_capacity(5);
        let mut invalid_trnxs1 = Vec::new();

        for trnx in trnxs.into_iter() {
            if trnx.is_valid {
                if valid_trnxs.len() == 5 {
                    panic!(
                        "Can only take a vector of 5 \
                        transactions: `trnxs.len() != 5`"
                    );
                }
                valid_trnxs.push(trnx);
            } else {
                invalid_trnxs1.push(trnx);
            }
        }
        if valid_trnxs.is_empty() {
            return Err("No valid transactions.");
        }

        let block = pow(prev, &Rc::new(valid_trnxs));
        self.chain.push(Rc::new(block));

        let mut invalid_trnxs2 = None;
        if invalid_trnxs1.len() > 0 {
            invalid_trnxs2 = Some(invalid_trnxs1);
        }

        Ok((Rc::clone(&self.chain[self.chain.len() - 1]), invalid_trnxs2))
    }
}
