import * as anchor from "@coral-xyz/anchor";
import BN from 'bn.js';
import { Keypair, PublicKey } from "@solana/web3.js";
import type { ExtendAccount } from "../target/types/extend_account"

(async () => {
  try {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const PROGRAM: anchor.Program<ExtendAccount> = anchor.workspace.extendAccount;

    // // Create a new Position account (keypair variant)
    const positionKP = Keypair.generate();
    const pair = Keypair.generate().publicKey;
    const positionMint = Keypair.generate().publicKey;
    const lowerBinId = 1;
    const upperBinId = 2;

    console.log("Payer:", provider.wallet.publicKey.toBase58());
    console.log("Position account:", positionKP.publicKey.toBase58());

    // 1) create_position
    const sig1 = await PROGRAM.methods
      .createPosition(pair, positionMint, lowerBinId, upperBinId)
      .accounts({
        position: positionKP.publicKey,
        payer: provider.wallet.publicKey,
      })
      .signers([positionKP])
      .rpc();
    console.log("createPosition tx:", sig1);

    // 2) add_data_to_position
    const data = new BN("12345678901234567890"); // example u128
    const sig2 = await PROGRAM.methods
      .addDataToPosition(data)
      .accounts({
        position: positionKP.publicKey,
        payer: provider.wallet.publicKey,
      })
      .rpc();
    console.log("addDataToPosition tx:", sig2);

    // const position = new PublicKey("29zUGazDEj4omN3jCsKjxRTCuKfUiXMJdNS9Yn9pkwXm");

    // const ai = await provider.connection.getAccountInfo(position);
    // if (!ai) {
    //     console.log("Account not found");
    //     return;
    // }

    // const buf = ai.data; // Buffer
    // if (buf.length < 16) {
    //     console.log("No appended data yet");
    //     return;
    // }

    // // Lấy 16 byte cuối (LE) -> u128
    // const last16 = buf.subarray(buf.length - 16);
    // const lastBn = new BN(last16, "le"); // bn.js đọc little-endian
    // console.log("Last appended u128:", lastBn.toString(10));


    console.log("All done.");
  } catch (e) {
    console.error(e);
    process.exit(1);
  }
})();
