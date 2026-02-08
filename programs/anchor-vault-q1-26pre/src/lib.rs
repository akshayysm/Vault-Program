use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer, transfer};

declare_id!("G4DGxmq8CSQ86nSgHdd1Mt14eHaCv5XfecAgMTzsZdUK");

#[program]
pub mod anchor_vault_q1_26pre {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.initialize(&ctx.bumps)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.deposit(amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        ctx.accounts.withdraw(amount)
    }

    pub fn close(ctx: Context<Close>) -> Result<()> {
        ctx.accounts.close()
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        seeds = [b"state", user.key().as_ref()],
        bump,
        space = 8 + VaultState::INIT_SPACE,
    )]
    pub vault_state: Account<'info, VaultState>,

    /// CHECK: PDA account for SOL storage
    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump,
    )]
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    fn initialize(&mut self, bumps: &InitializeBumps) -> Result<()> {
        let rent = Rent::get()?;
        let rent_exempt = rent.minimum_balance(0);

        let state_key = self.vault_state.key();
        let seeds = &[b"vault", state_key.as_ref(), &[bumps.vault]];
        let signer = &[&seeds[..]];

        let create_ctx = CpiContext::new_with_signer(
            self.system_program.to_account_info(),
            system_program::CreateAccount {
                from: self.user.to_account_info(),
                to: self.vault.to_account_info(),
            },
            signer,
        );

        system_program::create_account(create_ctx, rent_exempt, 0, &system_program::ID)?;

        self.vault_state.owner = self.user.key();
        self.vault_state.state_bump = bumps.vault_state;
        self.vault_state.vault_bump = bumps.vault;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds = [b"state", user.key().as_ref()],
        bump = vault_state.state_bump,
        constraint = vault_state.owner == user.key()
    )]
    pub vault_state: Account<'info, VaultState>,

    /// CHECK: PDA account for SOL storage
    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump = vault_state.vault_bump,
    )]
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> Deposit<'info> {
    pub fn deposit(&mut self, amount: u64) -> Result<()> {
        let cpi_ctx = CpiContext::new(
            self.system_program.to_account_info(),
            Transfer {
                from: self.user.to_account_info(),
                to: self.vault.to_account_info(),
            },
        );
        transfer(cpi_ctx, amount)
    }
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds = [b"state", user.key().as_ref()],
        bump = vault_state.state_bump,
        constraint = vault_state.owner == user.key()
    )]
    pub vault_state: Account<'info, VaultState>,

    /// CHECK: PDA account signed by program
    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump = vault_state.vault_bump,
    )]
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&mut self, amount: u64) -> Result<()> {
        let state_key = self.vault_state.key();
        let seeds = &[b"vault", state_key.as_ref(), &[self.vault_state.vault_bump]];
        let signer = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            self.system_program.to_account_info(),
            Transfer {
                from: self.vault.to_account_info(),
                to: self.user.to_account_info(),
            },
            signer,
        );

        transfer(cpi_ctx, amount)
    }
}

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        close = user,
        seeds = [b"state", user.key().as_ref()],
        bump = vault_state.state_bump,
        constraint = vault_state.owner == user.key()
    )]
    pub vault_state: Account<'info, VaultState>,

    /// CHECK: PDA account drained before close
    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump = vault_state.vault_bump,
    )]
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> Close<'info> {
    pub fn close(&mut self) -> Result<()> {
        let state_key = self.vault_state.key();
        let balance = **self.vault.to_account_info().lamports.borrow();

        if balance > 0 {
            let seeds = &[b"vault", state_key.as_ref(), &[self.vault_state.vault_bump]];
            let signer = &[&seeds[..]];

            let cpi_ctx = CpiContext::new_with_signer(
                self.system_program.to_account_info(),
                Transfer {
                    from: self.vault.to_account_info(),
                    to: self.user.to_account_info(),
                },
                signer,
            );

            transfer(cpi_ctx, balance)?;
        }

        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct VaultState {
    pub owner: Pubkey,
    pub state_bump: u8,
    pub vault_bump: u8,
}