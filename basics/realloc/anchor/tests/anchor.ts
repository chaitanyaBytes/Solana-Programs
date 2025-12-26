import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Anchor } from "../target/types/anchor";
import {
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  sendAndConfirmTransaction,
  SystemProgram,
} from "@solana/web3.js";
import { assert } from "chai";

describe("anchor", () => {
  // Configure the client to use the local cluster.
  let provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.anchor as Program<Anchor>;

  let payer = new Keypair();
  let messageAccount = new Keypair();

  // helper function to check the account data and message
  async function checkAccount(publicKey: PublicKey, expectedMessage: string) {
    const accountInfo = await provider.connection.getAccountInfo(publicKey);
    const accountData = await program.account.message.fetch(publicKey);

    // 8 bytes for the discriminator,
    // 4 bytes for the length of the message,
    // and the length of the message
    assert.equal(accountInfo.data.length, 8 + 4 + expectedMessage.length);
    assert.equal(accountData.message, expectedMessage);

    console.log(`Account Data Length: ${accountInfo.data.length}`);
    console.log(`Message: ${accountData.message}`);
  }

  before(async () => {
    await provider.connection
      .requestAirdrop(payer.publicKey, 2 * LAMPORTS_PER_SOL)
      .then((sig) => provider.connection.confirmTransaction(sig, "confirmed"));
  });

  it("initialize!", async () => {
    let messgae = "Hi there";

    await program.methods
      .initialise(messgae)
      .accountsPartial({
        payer: payer.publicKey,
        messageAccount: messageAccount.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([payer, messageAccount])
      .rpc();

    await checkAccount(messageAccount.publicKey, messgae);
  });

  it("update!", async () => {
    let messgae = "Hi there. I am using whatsapp";

    await program.methods
      .updateMessage(messgae)
      .accountsPartial({
        payer: payer.publicKey,
        messageAccount: messageAccount.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([payer])
      .rpc();

    await checkAccount(messageAccount.publicKey, messgae);
  });
});
