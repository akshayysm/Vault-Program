import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AnchorVaultQ126pre } from "../target/types/anchor_vault_q1_26pre";
import { expect } from "chai";

describe("anchor_vault_q1_26pre", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.AnchorVaultQ126pre as Program<AnchorVaultQ126pre>;
  const user = provider.wallet.publicKey;

  const [vaultStatePda, stateBump] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("state"), user.toBuffer()],
    program.programId
  );

  const [vaultPda, vaultBump] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), vaultStatePda.toBuffer()],
    program.programId
  );

  it("Initialize the vault", async () => {
    await program.methods.initialize().accountsStrict({
      user,
      vaultState: vaultStatePda,
      vault: vaultPda,
      systemProgram: anchor.web3.SystemProgram.programId,
    }).rpc();

    const vaultBalance = await provider.connection.getBalance(vaultPda);
    const rentExempt = await provider.connection.getMinimumBalanceForRentExemption(0);
    expect(vaultBalance).to.equal(rentExempt);
  });

  it("Deposit SOL into the vault", async () => {
    const depositAmount = anchor.web3.LAMPORTS_PER_SOL;

    const initialVaultBalance = await provider.connection.getBalance(vaultPda);

    await program.methods.deposit(new anchor.BN(depositAmount)).accountsStrict({
      user,
      vault: vaultPda,
      vaultState: vaultStatePda,
      systemProgram: anchor.web3.SystemProgram.programId,
    }).rpc();

    const finalVaultBalance = await provider.connection.getBalance(vaultPda);
    expect(finalVaultBalance).to.equal(initialVaultBalance + depositAmount);
  });

  it("Withdraw SOL from the vault", async () => {
    const withdrawAmount = anchor.web3.LAMPORTS_PER_SOL / 2;

    const initialVaultBalance = await provider.connection.getBalance(vaultPda);

    await program.methods.withdraw(new anchor.BN(withdrawAmount)).accountsStrict({
      user,
      vault: vaultPda,
      vaultState: vaultStatePda,
      systemProgram: anchor.web3.SystemProgram.programId,
    }).rpc();

    const finalVaultBalance = await provider.connection.getBalance(vaultPda);
    expect(finalVaultBalance).to.equal(initialVaultBalance - withdrawAmount);
  });

  it("Close the vault", async () => {
    await program.methods.close().accountsStrict({
      user,
      vault: vaultPda,
      vaultState: vaultStatePda,
      systemProgram: anchor.web3.SystemProgram.programId,
    }).rpc();

    expect(await provider.connection.getBalance(vaultPda)).to.equal(0);

    const vaultStateInfo = await provider.connection.getAccountInfo(vaultStatePda);
    expect(vaultStateInfo).to.be.null;
  });
});