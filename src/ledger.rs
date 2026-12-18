pub fn transfer(data: &mut [u64; 3], from: usize, to: usize, amount: u64) -> Result<(), String> {
    if !(1..3).contains(&from) || !(1..3).contains(&to) {
        return Err("Неизвестный счёт".into());
    }
    if from == to {
        return Err(String::from("Sender and recipien is equal"));
    }
    if amount == 0 {
        return Err(String::from("Transfer sum = 0"));
    }
    let n_from = from - 1;
    let n_to = to - 1;

    if data.len() < n_from || data.len() < n_to {
        return Err(String::from("Sender or Recipient doesn't contains in data"));
    }

    let left = data[n_from]
        .checked_sub(amount)
        .ok_or("Недостаточно средств")?;
    let right = data[n_to].checked_add(amount).ok_or("Переполнение баланса")?;

    data[n_from] = left;
    data[n_to] = right;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::transfer;

    #[test]
    fn first_payment() {
        let mut balances = [100, 0, 0];
        transfer(&mut balances, 1, 2, 30).unwrap();
        println!("После перевода: {balances:?}");
        assert_eq!(balances, [70, 30, 0]);
        assert_eq!(balances.iter().sum::<u64>(), 100);
    }

    #[test]
    fn reject_without_changes() {
        let mut balances = [70, 30, 0];
        for (from, to, amount) in [(1, 3, 80), (1, 1, 5), (1, 2, 0), (0, 2, 5), (1, 4, 5)] {
            assert!(transfer(&mut balances, from, to, amount).is_err());
            assert_eq!(balances, [70, 30, 0]);
        }
    }

    #[test]
    fn no_partial_write_on_overflow() {
        let mut balances = [1, u64::MAX, 0];
        assert!(transfer(&mut balances, 1, 2, 1).is_err());
        assert_eq!(balances, [1, u64::MAX, 0]);
    }
}
