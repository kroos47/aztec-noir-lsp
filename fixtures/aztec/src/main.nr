// Aztec contract fixture (aztec-nr v6). The extension should pick aztec-nargo here in auto mode.
use aztec::macros::aztec;

#[aztec]
pub contract Counter {
    use aztec::{
        macros::{functions::{external, initializer}, storage::storage},
        protocol::address::AztecAddress,
        state_vars::{Map, PublicMutable},
    };

    global MAX_COUNT: u64 = 100;

    #[storage]
    struct Storage<Context> {
        counters: Map<AztecAddress, PublicMutable<u64, Context>, Context>,
    }

    #[external("public")]
    #[initializer]
    fn constructor(owner: AztecAddress) {
        self.storage.counters.at(owner).write(0);
    }

    #[external("public")]
    fn increment(owner: AztecAddress) {
        let current = self.storage.counters.at(owner).read();
        assert(current < MAX_COUNT, "too big");
        self.storage.counters.at(owner).write(current + 1);
    }

    #[external("utility")]
    unconstrained fn get(owner: AztecAddress) -> u64 {
        self.storage.counters.at(owner).read()
    }
}

