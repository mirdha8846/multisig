use anchor_lang::prelude::*;
use solana_program::instruction::Instruction;
declare_id!("2YsAx75x5ws4cmNj1fa4n639TpsgWfkjrAbKhkhrrvqL");


// constants for space
const MAX_OWNERS: usize = 5;
const MAX_ACCOUNTS_IN_PROPOSAL: usize = 5;
const MAX_INSTRUCTION_DATA: usize = 1024;


#[program]
pub mod backend {
    use anchor_lang::solana_program::{instruction::Instruction, program::invoke_signed};

    use super::*;

    pub fn create_multisig(ctx: Context<CreateMultisig>,owners:Vec<Pubkey>,threshold:u8) -> Result<()> {
        require!(owners.len() <= MAX_OWNERS, ErrorCode::TooManyOwners);
        require!(threshold > 0 && threshold <= owners.len() as u8, ErrorCode::BadThreshold);
        msg!("Creating multisig: {:?}", ctx.accounts.mutisig_account.key());
        let mut multisig = & mut ctx.accounts.mutisig_account;
        multisig.owners = owners;
        multisig.threshold = threshold;
        multisig.authority = ctx.accounts.payer.key();
         multisig.bump = ctx.bumps.mutisig_account;
        Ok(())
    }

    pub fn create_proposal(ctx: Context<CreateProposal>,program_id:Pubkey,accounts:Vec<CpiAccounts>,data:Vec<u8>) -> Result<()> {
        require!(accounts.len() <= MAX_ACCOUNTS_IN_PROPOSAL, ErrorCode::TooManyAccounts);
        require!(data.len() <= MAX_INSTRUCTION_DATA, ErrorCode::InstructionDataTooLarge);
        let mut proposal = &mut ctx.accounts.proposal_account;
        proposal.creator = ctx.accounts.payer.key();
        proposal.multisig = ctx.accounts.multisig_account.key();
        proposal.program_id = program_id;
        proposal.accounts = accounts;
        proposal.data = data;
    
        msg!("Creating proposal: {:?}", ctx.accounts.proposal_account.key());
        Ok(())
    }

    pub fn approve(ctx: Context<Approval>) -> Result<()> {

        msg!("Approving proposal: {:?}", ctx.accounts.proposal_account.key());
        let multisig = &ctx.accounts.multisig_account;
        let proposal = &mut ctx.accounts.proposal_account;
        let approval =  ctx.accounts.signer.key();
        let owner_index = multisig.owners.iter().position(|x| x == &approval.key()).ok_or(ErrorCode::NotOwner)?;
          require!(!proposal.approvals[owner_index], ErrorCode::AlreadyApproved);
          proposal.approvals[owner_index] = true;
        Ok(())
    }

    pub fn execute(ctx: Context<Execute>) -> Result<()> {
         let multisig = &ctx.accounts.multisig_account;
        let proposal = &mut ctx.accounts.proposal_account;

        require!(!proposal.executed, ErrorCode::AlreadyExecuted);
        require!(!proposal.is_executing, ErrorCode::Reentrancy);


        // msg!("Executing proposal: {:?}", ctx.accounts.proposal_account.key());

        // count approvals
        let approvals = proposal.approvals.iter().filter(|&&x| x).count();
        require!(approvals >= multisig.threshold as usize, ErrorCode::InsufficientApprovals);

        // Build AccountMeta list and verify remaining_accounts match
        let expected_len = proposal.accounts.len();
        require!(ctx.remaining_accounts.len() == expected_len, ErrorCode::RemainingAccountsMismatch);
         // map stored accounts to AccountMeta and ensure the remaining_accounts pubkeys match
        for (i, stored) in proposal.accounts.iter().enumerate() {
            let ai = &ctx.remaining_accounts[i];
            require!(ai.key == &stored.pubkey, ErrorCode::RemainingAccountsMismatch);
            // writable/signers flags are expected to be set properly by client; we trust them here but could validate owners
        }
        proposal.is_executing = true;
         // Build Instruction
        let ix = Instruction {
            program_id: proposal.program_id,
            //isme accounts me abhi bs public keys and signer and writeble ka data h actual account me invokesigned me send krunga
            accounts: proposal
                .accounts
                .iter()
                .map(|a| solana_program::instruction::AccountMeta {
                    pubkey: a.pubkey,
                    is_signer: a.is_signer,
                    is_writable: a.is_writable,
                })
                .collect(),
            data: proposal.data.clone(),
        };
       
        let signer_seeds: &[&[u8]] = &[
            b"multisig",
            multisig.authority.as_ref(),
            &[multisig.bump],
        ];

        // invoke_signed with remaining_accounts (as AccountInfo slice)
        invoke_signed(
            &ix,
            &ctx.remaining_accounts,
            &[signer_seeds],
        )?;

        proposal.executed = true;
        proposal.is_executing = false;
        // Build Instruction
        Ok(())
    }
}




#[derive(Accounts)]
pub struct CreateMultisig<'info>{
    #[account(init,payer=payer,seeds=[b"mutisig",payer.key().as_ref()],bump,space=8+Multisig::space)]
    pub mutisig_account :Account<'info,Multisig>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info,System>,
}


#[derive(Accounts)]
pub struct CreateProposal<'info>{
     #[account(
        mut,
        seeds = [b"mutisig", multisig_account.authority.as_ref()],
        bump = multisig_account.bump
    )]
    pub multisig_account: Account<'info, Multisig>,
    #[account(init,payer=payer,space=8+Proposal::space)]
    pub proposal_account: Account<'info, Proposal>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct Approval<'info>{
     #[account(
        mut,
        seeds = [b"mutisig", multisig_account.authority.as_ref()],
        bump = multisig_account.bump
    )]
    pub multisig_account: Account<'info, Multisig>,
    #[account(mut)]
    pub proposal_account: Account<'info, Proposal>,
    pub signer: Signer<'info>,
}

#[derive(Accounts)]
pub struct Execute<'info> {
    #[account(
        mut,
        seeds = [b"mutisig", multisig_account.authority.as_ref()],
        bump = multisig_account.bump
    )]
    pub multisig_account: Account<'info, Multisig>,
    #[account(mut)]
    pub proposal_account: Account<'info, Proposal>,
}


#[derive(AnchorDeserialize,AnchorSerialize,Clone)]
pub struct CpiAccounts{
    pub pubkey: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}

#[account]
pub struct Multisig{
    pub authority: Pubkey,
    pub owners: Vec<Pubkey>,
    pub threshold: u8,
    pub bump: u8
}
#[account]
pub struct Proposal{
    pub creator: Pubkey,
    pub multisig: Pubkey,
    pub program_id: Pubkey,
    pub accounts: Vec<CpiAccounts>,
    pub data: Vec<u8>,
    pub approvals: Vec<bool>,
    pub executed: bool,
    pub is_executing: bool,
    pub bump: u8,


}

impl Multisig {
    pub const space:usize = 32+4+MAX_OWNERS*32+1+1;
}

impl Proposal {
    pub const space:usize = 32+32+32
    +4+MAX_ACCOUNTS_IN_PROPOSAL*32
    +4+MAX_INSTRUCTION_DATA
    +4+MAX_OWNERS+1+1+1;
}

#[error_code]
pub enum ErrorCode {
     #[msg("Too many owners")]
    TooManyOwners,
    #[msg("Bad threshold")]
    BadThreshold,
    #[msg("Too many accounts in proposal")]
    TooManyAccounts,
    #[msg("Instruction data too large")]
    InstructionDataTooLarge,
    #[msg("Signer not an owner")]
    NotOwner,
    #[msg("Already approved")]
    AlreadyApproved,
    #[msg("Already executed")]
    AlreadyExecuted,
    #[msg("Insufficient approvals")]
    InsufficientApprovals,
    #[msg("Remaining accounts mismatch")]
    RemainingAccountsMismatch,
    #[msg("try to cpi again in same contract")]
    Reentrancy
}