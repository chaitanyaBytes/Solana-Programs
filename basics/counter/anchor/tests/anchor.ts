import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Anchor as CounterAnchor } from "../target/types/anchor";
import { Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { assert } from "chai";

describe("counter_anchor", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.anchor as Program<CounterAnchor>;

  const payer = new Keypair();
  const counterAccount = new Keypair();

  it("Initialize Counter!", async () => {
    await provider.connection
      .requestAirdrop(payer.publicKey, 2 * LAMPORTS_PER_SOL)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));

    await program.methods
      .initialize()
      .accounts({
        payer: payer.publicKey,
        counter: counterAccount.publicKey,
      })
      .signers([payer, counterAccount])
      .rpc();

    console.log("The counter in initialised");

    const currentCount = await program.account.counter.fetch(
      counterAccount.publicKey
    );

    assert(
      currentCount.count.toNumber() === 0,
      "Expected initialized count to be 0"
    );
  });

  it("increment counter", async () => {
    await program.methods
      .increment()
      .accounts({ counter: counterAccount.publicKey })
      .rpc();

    const currentCount = await program.account.counter.fetch(
      counterAccount.publicKey
    );

    assert(currentCount.count.toNumber() === 1, "Expected counter to be 1");
  });

  it("increment counter again", async () => {
    await program.methods
      .increment()
      .accounts({ counter: counterAccount.publicKey })
      .rpc();

    const currentCount = await program.account.counter.fetch(
      counterAccount.publicKey
    );

    assert(currentCount.count.toNumber() === 2, "Expected counter to be 1");
  });
});
