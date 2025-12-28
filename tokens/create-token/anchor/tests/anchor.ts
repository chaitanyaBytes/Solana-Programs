import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CreateTokenAnchor as Anchor } from "../target/types/create_token_anchor";
import { Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";

describe("anchor", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.create_token_anchor as Program<Anchor>;

  const payer = new Keypair();

  const metadata = {
    name: "Solana Gold",
    symbol: "GOLDSOL",
    uri: "https://raw.githubusercontent.com/solana-developers/program-examples/new-examples/tokens/tokens/.assets/spl-token.json",
  };

  before(async () => {
    await provider.connection
      .requestAirdrop(payer.publicKey, LAMPORTS_PER_SOL * 2)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));
  });

  it("Create an NFT!", async () => {
    const mintKeypair = new Keypair();

    const tx_sig = await program.methods
      .createTokenMint(0, metadata.name, metadata.symbol, metadata.uri)
      .accountsPartial({
        payer: payer.publicKey,
        mintAccount: mintKeypair.publicKey,
      })
      .signers([payer, mintKeypair])
      .rpc();

    console.log("Success!");
    console.log(`Mint Address: ${mintKeypair.publicKey}`);
    console.log(`Transaction Signature: ${tx_sig}`);
  });

  it("Create an SPL token!", async () => {
    const mintKeypair = new Keypair();

    const tx_sig = await program.methods
      .createTokenMint(9, metadata.name, metadata.symbol, metadata.uri)
      .accountsPartial({
        payer: payer.publicKey,
        mintAccount: mintKeypair.publicKey,
      })
      .signers([payer, mintKeypair])
      .rpc();

    console.log("Success!");
    console.log(`Mint Address: ${mintKeypair.publicKey}`);
    console.log(`Transaction Signature: ${tx_sig}`);
  });
});
