// Generated from the formal specification for bank_account.
// Preconditions guard calls; invalid-input behavior is intentionally unspecified.
use my_crate::BankAccount;

#[cfg(test)]
mod generated_spec_tests {
    use super::*;

    #[test]
    fn generated_contract_scenarios() {
        let mut sut: my_crate::BankAccount = BankAccount::new();
        // Abstract state balance: i64.
        assert_eq!(sut.balance, 0, "initial state for balance");
        assert!((sut.balance >= 0), "invariant failed");
        let mut __calls_0 = 0usize;
        let mut __calls_1 = 0usize;

        // Scenario pass 1.

        // deposit, candidate set 1.
        let amount = 0;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 2.
        let amount = 1;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 3.
        let amount = 2;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 4.
        let amount = 10;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 5.
        let amount = -1;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // withdraw, candidate set 1.
        let amount = 0;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 2.
        let amount = 1;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 3.
        let amount = 2;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 4.
        let amount = 10;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 5.
        let amount = -1;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // Scenario pass 2.

        // deposit, candidate set 1.
        let amount = 0;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 2.
        let amount = 1;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 3.
        let amount = 2;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 4.
        let amount = 10;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 5.
        let amount = -1;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // withdraw, candidate set 1.
        let amount = 0;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 2.
        let amount = 1;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 3.
        let amount = 2;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 4.
        let amount = 10;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 5.
        let amount = -1;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // Scenario pass 3.

        // deposit, candidate set 1.
        let amount = 0;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 2.
        let amount = 1;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 3.
        let amount = 2;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 4.
        let amount = 10;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // deposit, candidate set 5.
        let amount = -1;
        let __old_balance = sut.balance;
        if (amount > 0) {
            sut.deposit(amount);
            assert!((sut.balance == (__old_balance + amount)), "postcondition failed for deposit");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_0 += 1;
        }

        // withdraw, candidate set 1.
        let amount = 0;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 2.
        let amount = 1;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 3.
        let amount = 2;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 4.
        let amount = 10;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }

        // withdraw, candidate set 5.
        let amount = -1;
        let __old_balance = sut.balance;
        if (amount > 0) && (amount <= sut.balance) {
            sut.withdraw(amount);
            assert!((sut.balance == (__old_balance - amount)), "postcondition failed for withdraw");
            assert!((sut.balance >= 0), "invariant failed");
            __calls_1 += 1;
        }
        assert!(__calls_0 > 0, "no valid generated input reached operation deposit");
        assert!(__calls_1 > 0, "no valid generated input reached operation withdraw");
    }
}

