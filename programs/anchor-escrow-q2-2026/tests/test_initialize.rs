#[cfg(test)]
mod tests {

    use {
        anchor_lang::{
            prelude::msg,
            solana_program::{instruction::Instruction, program_pack::Pack},
            system_program::ID as SYSTEM_PROGRAM_ID,
            AccountDeserialize, InstructionData, ToAccountMetas,
        },
        anchor_spl::{
            associated_token::{self, ID as ASSOCIATED_TOKEN_PROGRAM_ID},
            token::spl_token,
        },
        litesvm::LiteSVM,
        litesvm_token::{
            spl_token::ID as TOKEN_PROGRAM_ID, CreateAssociatedTokenAccount, CreateMint, MintTo,
        },
        solana_keypair::Keypair,
        solana_message::Message,
        solana_pubkey::Pubkey,
        solana_signer::Signer,
        solana_transaction::Transaction,
    };

    fn setup() -> (LiteSVM, Keypair) {
        let program_id = anchor_escrow_q2_2026::id();
        let payer = Keypair::new();
        let mut svm = LiteSVM::new();
        let bytes = include_bytes!("../../../target/deploy/anchor_escrow_q2_2026.so");
        svm.add_program(program_id, bytes).unwrap();
        svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

        (svm, payer)
    }

    #[test]
    fn test_make_and_take() {
        let (mut program, payer) = setup();

        let maker = payer.pubkey();

        let mint_a = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        msg!("Mint A: {}\n", mint_a);

        let mint_b = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        msg!("Mint B: {}\n", mint_b);

        let maker_ata_a = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_a)
            .owner(&maker)
            .send()
            .unwrap();
        msg!("Maker ATA A: {}\n", maker_ata_a);

        let escrow = Pubkey::find_program_address(
            &[b"escrow", maker.as_ref(), &123u64.to_le_bytes()],
            &anchor_escrow_q2_2026::id(),
        )
        .0;
        msg!("Escrow PDA: {}\n", escrow);

        let vault = associated_token::get_associated_token_address(&escrow, &mint_a);
        msg!("Vault PDA: {}\n", vault);

        MintTo::new(&mut program, &payer, &mint_a, &maker_ata_a, 1000000000)
            .send()
            .unwrap();

        let make_ix = Instruction {
            program_id: anchor_escrow_q2_2026::id(),
            accounts: anchor_escrow_q2_2026::accounts::Make {
                maker: maker,
                mint_a: mint_a,
                mint_b: mint_b,
                maker_ata_a: maker_ata_a,
                escrow: escrow,
                vault: vault,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(None),
            data: anchor_escrow_q2_2026::instruction::Make {
                deposit: 10,
                seed: 123u64,
                receive: 10,
            }
            .data(),
        };

        let message = Message::new(&[make_ix], Some(&payer.pubkey()));
        let recent_blockhash = program.latest_blockhash();

        let transaction = Transaction::new(&[&payer], message, recent_blockhash);

        let tx = program.send_transaction(transaction).unwrap();

        msg!("\n\nMake transaction sucessfull");
        msg!("CUs Consumed: {}", tx.compute_units_consumed);
        msg!("Tx Signature: {}", tx.signature);

        let vault_account = program.get_account(&vault).unwrap();
        let vault_data = spl_token::state::Account::unpack(&vault_account.data).unwrap();
        assert_eq!(vault_data.amount, 10);
        assert_eq!(vault_data.owner, escrow);
        assert_eq!(vault_data.mint, mint_a);

        let escrow_account = program.get_account(&escrow).unwrap();
        let escrow_data = anchor_escrow_q2_2026::state::Escrow::try_deserialize(
            &mut escrow_account.data.as_ref(),
        )
        .unwrap();
        assert_eq!(escrow_data.seed, 123u64);
        assert_eq!(escrow_data.maker, maker);
        assert_eq!(escrow_data.mint_a, mint_a);
        assert_eq!(escrow_data.mint_b, mint_b);
        assert_eq!(escrow_data.receive, 10);

        let taker_keypair = Keypair::new();
        let taker = taker_keypair.pubkey();
        //Airdrop SOL to taker
        program.airdrop(&taker, 3_000_000_000).unwrap();
        msg!(
            "Taker balance after airdrop: {}",
            program.get_balance(&taker).unwrap()
        );

        let taker_ata_a = CreateAssociatedTokenAccount::new(&mut program, &taker_keypair, &mint_a)
            .owner(&taker)
            .send()
            .unwrap();
        msg!("Taker ATA A: {}\n", taker_ata_a);

        let taker_ata_b = CreateAssociatedTokenAccount::new(&mut program, &taker_keypair, &mint_b)
            .owner(&taker)
            .send()
            .unwrap();

        let maker_ata_b = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_b)
            .owner(&maker)
            .send()
            .unwrap();
        msg!("Taker ATA B: {}\n", maker_ata_b);

        MintTo::new(&mut program, &payer, &mint_b, &taker_ata_b, 2000000000)
            .send()
            .unwrap();

        let take_ix = Instruction {
            program_id: anchor_escrow_q2_2026::id(),
            accounts: anchor_escrow_q2_2026::accounts::Take {
                taker: taker,
                maker: maker,
                mint_a: mint_a,
                mint_b: mint_b,
                taker_ata_a: associated_token::get_associated_token_address(&taker, &mint_a),
                taker_ata_b: taker_ata_b,
                maker_ata_b: associated_token::get_associated_token_address(&maker, &mint_b),
                escrow: escrow,
                vault: vault,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(None),
            data: anchor_escrow_q2_2026::instruction::Take {}.data(),
        };

        let take_message = Message::new(&[take_ix], Some(&taker));

        let take_transaction =
            Transaction::new(&[&taker_keypair], take_message, program.latest_blockhash());
        let take_tx = program.send_transaction(take_transaction).unwrap();
        msg!("\n\nTake transaction sucessfull");
        msg!("CUs Consumed: {}", take_tx.compute_units_consumed);
        msg!("Tx Signature: {}", take_tx.signature);

        // verify vault has been emptied and closed
        let vault_account_after_take = program.get_account(&vault);
        assert!(vault_account_after_take.is_none());

        let taker_ata_a_account = program.get_account(&taker_ata_a);
        let taker_ata_a_data =
            spl_token::state::Account::unpack(&taker_ata_a_account.unwrap().data).unwrap();
        assert_eq!(taker_ata_a_data.amount, 10);
        assert_eq!(taker_ata_a_data.owner, taker);
        assert_eq!(taker_ata_a_data.mint, mint_a);

        let maker_ata_b_account = program.get_account(&maker_ata_b);
        let maker_ata_b_data =
            spl_token::state::Account::unpack(&maker_ata_b_account.unwrap().data).unwrap();
        assert!(maker_ata_b_data.amount >= 10);
        assert_eq!(maker_ata_b_data.owner, maker);
        assert_eq!(maker_ata_b_data.mint, mint_b);
    }
    #[test]
    fn test_make_and_refund() {
        let (mut program, payer) = setup();
        let maker = payer.pubkey();

        let mint_a = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        msg!("Mint A: {}\n", mint_a);

        let mint_b = CreateMint::new(&mut program, &payer)
            .decimals(6)
            .authority(&maker)
            .send()
            .unwrap();
        msg!("Mint B: {}\n", mint_b);

        let maker_ata_a = CreateAssociatedTokenAccount::new(&mut program, &payer, &mint_a)
            .owner(&maker)
            .send()
            .unwrap();
        msg!("Maker ATA A: {}\n", maker_ata_a);

        let escrow = Pubkey::find_program_address(
            &[b"escrow", maker.as_ref(), &123u64.to_le_bytes()],
            &anchor_escrow_q2_2026::id(),
        )
        .0;
        msg!("Escrow PDA: {}\n", escrow);

        let vault = associated_token::get_associated_token_address(&escrow, &mint_a);
        msg!("Vault PDA: {}\n", vault);

        MintTo::new(&mut program, &payer, &mint_a, &maker_ata_a, 1000000000)
            .send()
            .unwrap();

        let make_ix = Instruction {
            program_id: anchor_escrow_q2_2026::id(),
            accounts: anchor_escrow_q2_2026::accounts::Make {
                maker: maker,
                mint_a: mint_a,
                mint_b: mint_b,
                maker_ata_a: maker_ata_a,
                escrow: escrow,
                vault: vault,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(None),
            data: anchor_escrow_q2_2026::instruction::Make {
                deposit: 10,
                seed: 123u64,
                receive: 10,
            }
            .data(),
        };

        let message = Message::new(&[make_ix], Some(&payer.pubkey()));
        let recent_blockhash = program.latest_blockhash();

        let transaction = Transaction::new(&[&payer], message, recent_blockhash);

        let tx = program.send_transaction(transaction).unwrap();

        msg!("\n\nMake transaction sucessfull");
        msg!("CUs Consumed: {}", tx.compute_units_consumed);
        msg!("Tx Signature: {}", tx.signature);

        let vault_account = program.get_account(&vault).unwrap();
        let vault_data = spl_token::state::Account::unpack(&vault_account.data).unwrap();
        assert_eq!(vault_data.amount, 10);
        assert_eq!(vault_data.owner, escrow);
        assert_eq!(vault_data.mint, mint_a);

        let refund_ix = Instruction {
            program_id: anchor_escrow_q2_2026::id(),
            accounts: anchor_escrow_q2_2026::accounts::Refund {
                maker: maker,
                mint_a: mint_a,
                maker_ata_a: maker_ata_a,
                escrow: escrow,
                vault: vault,
                token_program: TOKEN_PROGRAM_ID,
                system_program: SYSTEM_PROGRAM_ID,
            }
            .to_account_metas(None),
            data: anchor_escrow_q2_2026::instruction::Refund {}.data(),
        };

        let refund_message = Message::new(&[refund_ix], Some(&payer.pubkey()));
        let refund_transaction =
            Transaction::new(&[&payer], refund_message, program.latest_blockhash());
        let refund_tx = program.send_transaction(refund_transaction).unwrap();
        msg!("\n\nRefund transaction sucessfull");
        msg!("CUs Consumed: {}", refund_tx.compute_units_consumed);
        msg!("Tx Signature: {}", refund_tx.signature);

        let vault_account_after_refund = program.get_account(&vault);
        assert!(vault_account_after_refund.is_none());

        let maker_ata_a_account = program.get_account(&maker_ata_a);
        let maker_ata_a_data =
            spl_token::state::Account::unpack(&maker_ata_a_account.unwrap().data).unwrap();
        assert_eq!(maker_ata_a_data.amount, 1000000000);
        assert_eq!(maker_ata_a_data.owner, maker);
        assert_eq!(maker_ata_a_data.mint, mint_a);
    }
}
