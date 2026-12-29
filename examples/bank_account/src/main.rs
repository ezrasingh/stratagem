use stratagem::time_machine::TimeMachine;
use stratagem::*;

type Money = i64;

/// A bank account is the context that commands operate on.
#[derive(Default, Commander)]
struct BankAccount {
    balance: Money,
}

impl BankAccount {
    pub fn balance(&self) -> Money {
        self.balance
    }
}

/// Deposits money into an account.
struct Deposit(Money);

impl Command<BankAccount> for Deposit {
    fn execute(&mut self, account: &mut BankAccount) {
        account.balance += self.0;
    }

    fn undo(&mut self, account: &mut BankAccount) {
        account.balance -= self.0;
    }
}

/// Withdraws money from an account.
struct Withdraw(Money);

impl Command<BankAccount> for Withdraw {
    fn execute(&mut self, account: &mut BankAccount) {
        account.balance -= self.0;
    }

    fn undo(&mut self, account: &mut BankAccount) {
        account.balance += self.0;
    }
}

fn main() {
    let account = BankAccount { balance: 1_000 };

    let mut account: TimeMachine<BankAccount> = account.into();

    account.execute(Deposit(500));
    account.execute(Withdraw(200));

    assert_eq!(account.machine.balance(), 1_300);

    account.undo();

    assert_eq!(account.machine.balance(), 1_500);

    account.undo();

    assert_eq!(account.machine.balance(), 1_000);
}
