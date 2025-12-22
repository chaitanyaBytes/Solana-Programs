import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CloseAccountAnchor as Anchor } from "../target/types/close_account_anchor";
import {
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  SystemProgram,
} from "@solana/web3.js";
import { assert, use } from "chai";

describe("anchor", () => {
  // Configure the client to use the local cluster.
  let provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.closeAccountAnchor as Program<Anchor>;

  let user = new Keypair();

  before(async () => {
    await provider.connection
      .requestAirdrop(user.publicKey, LAMPORTS_PER_SOL * 2)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));
  });

  it("create account!", async () => {
    let [userStatePda, bump] = PublicKey.findProgramAddressSync(
      [Buffer.from("user"), user.publicKey.toBuffer()],
      program.programId
    );

    const tx = await program.methods
      .createUser("name")
      .accountsPartial({
        user: user.publicKey,
        userState: userStatePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    console.log("Your transaction signature", tx);

    const dataFromPda = await program.account.userState.fetch(userStatePda);
    assert.equal(dataFromPda.name.toString(), "name");
    assert.equal(dataFromPda.user.toString(), user.publicKey.toString());
  });

  it("close account!", async () => {
    let [userStatePda, bump] = PublicKey.findProgramAddressSync(
      [Buffer.from("user"), user.publicKey.toBuffer()],
      program.programId
    );

    const tx = await program.methods
      .closeUser()
      .accountsPartial({
        user: user.publicKey,
        userState: userStatePda,
      })
      .signers([user])
      .rpc();

    const pda = await provider.connection.getAccountInfo(userStatePda);
    assert.isNull(pda);
    console.log("Your transaction signature", tx);
  });
});
