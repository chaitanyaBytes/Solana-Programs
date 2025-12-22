import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Hand } from "../target/types/hand";
import { Lever } from "../target/types/lever";

describe("cpi", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const hand = anchor.workspace.Hand as Program<Hand>;
  const lever = anchor.workspace.Lever as Program<Lever>;

  const powerAccount = new anchor.web3.Keypair();

  it("Initialise the level!", async () => {
    await lever.methods
      .initialize()
      .accounts({
        power: powerAccount.publicKey,
      })
      .signers([powerAccount])
      .rpc();
  });

  it("Pull the lever!", async () => {
    await hand.methods
      .pullLever("bablu")
      .accounts({
        power: powerAccount.publicKey,
      })
      .rpc();
  });

  it("Pull it again!", async () => {
    await hand.methods
      .pullLever("tiku")
      .accounts({
        power: powerAccount.publicKey,
      })
      .rpc();
  });
});
