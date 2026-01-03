import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Anchor } from "../target/types/anchor";
import { Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { getAccount, getAssociatedTokenAddressSync } from "@solana/spl-token";
import { BN } from "bn.js";
import { assert } from "chai";

describe("anchor", () => {
  // Configure the client to use the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.anchor as Program<Anchor>;

  let mintAuthority = new Keypair();
  let sender = new Keypair();
  let receiver = new Keypair();

  let mintKeypair = new Keypair();

  let senderAta = getAssociatedTokenAddressSync(
    mintKeypair.publicKey,
    sender.publicKey
  );
  let receiverAta = getAssociatedTokenAddressSync(
    mintKeypair.publicKey,
    receiver.publicKey
  );

  const metadata = {
    name: "Solana Gold",
    symbol: "GOLDSOL",
    uri: "https://raw.githubusercontent.com/solana-developers/program-examples/new-examples/tokens/tokens/.assets/spl-token.json",
  };

  before(async () => {
    await provider.connection
      .requestAirdrop(mintAuthority.publicKey, 2 * LAMPORTS_PER_SOL)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));

    await provider.connection
      .requestAirdrop(sender.publicKey, 2 * LAMPORTS_PER_SOL)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));

    await provider.connection
      .requestAirdrop(receiver.publicKey, 2 * LAMPORTS_PER_SOL)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));
  });

  it("Create Mint!", async () => {
    await program.methods
      .createToken(metadata.name, metadata.symbol, metadata.uri)
      .accounts({
        payer: mintAuthority.publicKey,
        mintAccount: mintKeypair.publicKey,
      })
      .signers([mintAuthority, mintKeypair])
      .rpc();

    console.log("minted successfully");
    console.log("mint address:", mintKeypair.publicKey);
  });

  it("Mint tokens!", async () => {
    const amount = new BN(100);
    await program.methods
      .mintToken(amount)
      .accounts({
        mintAccount: mintKeypair.publicKey,
        mintAuthority: mintAuthority.publicKey,
        recipient: sender.publicKey,
      })
      .signers([mintAuthority])
      .rpc();
    console.log("minting sucessful");

    let tokenBal = (await getAccount(provider.connection, senderAta)).amount;
    assert(amount.toString(), tokenBal.toString());
  });

  it("transfer tokens!", async () => {
    const amount = new BN(50);
    await program.methods
      .transferTokens(amount)
      .accounts({
        sender: sender.publicKey,
        receiver: receiver.publicKey,
        mintAccount: mintKeypair.publicKey,
      })
      .signers([sender])
      .rpc();
  });
});
