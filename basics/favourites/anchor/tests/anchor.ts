import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Anchor } from "../target/types/anchor";
import { Keypair, LAMPORTS_PER_SOL, PublicKey } from "@solana/web3.js";
import { assert } from "chai";

describe("anchor", () => {
  // Configure the client to use the local cluster.
  let provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.anchor as Program<Anchor>;

  const user1 = new Keypair();
  const user2 = new Keypair();

  const favoriteNumber = new anchor.BN(23);
  const favoriteColor = "purple";
  const favoriteHobbies = ["skiing", "skydiving", "biking"];

  before(async () => {
    await provider.connection
      .requestAirdrop(user1.publicKey, 2 * LAMPORTS_PER_SOL)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));
  });

  it("set favourites!", async () => {
    const [favPda, bump] = PublicKey.findProgramAddressSync(
      [Buffer.from("fav"), user1.publicKey.toBuffer()],
      program.programId
    );

    await program.methods
      .setFavorites(favoriteNumber, favoriteColor, favoriteHobbies)
      .accounts({
        user: user1.publicKey,
      })
      .signers([user1])
      .rpc();

    const dataFromPda = await program.account.favourites.fetch(favPda);
    // And make sure it matches!
    assert.equal(dataFromPda.color, favoriteColor);
    // A little extra work to make sure the BNs are equal
    assert.equal(dataFromPda.number.toString(), favoriteNumber.toString());
    // And check the hobbies too
    assert.deepEqual(dataFromPda.hobbies, favoriteHobbies);
  });

  it("get favourites", async () => {
    const [favPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("fav"), user1.publicKey.toBuffer()],
      program.programId
    );

    const txSig = await program.methods
      .getFavourites()
      .accounts({
        user: user1.publicKey,
        favourites: favPda,
      })
      .signers([user1])
      .rpc();

    console.log("\n=== getFavourites Output ===");
    console.log("Transaction Signature:", txSig);

    // Fetch and display transaction logs
    const tx = await provider.connection.getTransaction(txSig, {
      commitment: "confirmed",
      maxSupportedTransactionVersion: 0,
    });

    console.log("\nTransaction Logs:");
    tx?.meta?.logMessages?.forEach((log) => console.log("  ", log));
  });

  it("get favourites by other user", async () => {
    const [favPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("fav"), user1.publicKey.toBuffer()],
      program.programId
    );

    try {
      const txSig = await program.methods
        .getFavourites()
        .accounts({
          user: user1.publicKey,
          favourites: favPda,
        })
        .signers([user2])
        .rpc();

      console.log("\n=== getFavourites Output ===");
      console.log("Transaction Signature:", txSig);

      // Fetch and display transaction logs
      const tx = await provider.connection.getTransaction(txSig, {
        commitment: "confirmed",
        maxSupportedTransactionVersion: 0,
      });

      console.log("\nTransaction Logs:");
      tx?.meta?.logMessages?.forEach((log) => console.log("  ", log));
    } catch (e: any) {
      console.log("Expected error caught:", e.message);
    }
  });

  it("reset favourite data", async () => {
    const [favPda, bump] = PublicKey.findProgramAddressSync(
      [Buffer.from("fav"), user1.publicKey.toBuffer()],
      program.programId
    );

    await program.methods
      .setFavorites(favoriteNumber, favoriteColor, favoriteHobbies)
      .accounts({
        user: user1.publicKey,
      })
      .signers([user1])
      .rpc();

    const dataFromPda = await program.account.favourites.fetch(favPda);
    // And make sure it matches!
    assert.equal(dataFromPda.color, favoriteColor);
    // A little extra work to make sure the BNs are equal
    assert.equal(dataFromPda.number.toString(), favoriteNumber.toString());
    // And check the hobbies too
    assert.deepEqual(dataFromPda.hobbies, favoriteHobbies);
  });
});
