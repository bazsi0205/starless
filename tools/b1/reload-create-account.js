// Starless B1 - create a local Reload Backend account directly in its MongoDB database.
//
// Run from the Reload Backend directory (the controller script does this):
//   node reload-create-account.js <email> <username>
// The password is read from the STARLESS_ACCOUNT_PASSWORD environment variable
// so it does not show up in the process command line.

const fs = require("fs");
const path = require("path");
const { createRequire } = require("module");

const reloadDir = process.cwd();
const localRequire = createRequire(path.join(reloadDir, "package.json"));
const mongoose = localRequire("mongoose");

async function main() {
    const email = (process.argv[2] || "").trim();
    const username = (process.argv[3] || "").trim();
    const password = process.env.STARLESS_ACCOUNT_PASSWORD || "";

    if (!email || !username || !password) {
        console.error("Usage: STARLESS_ACCOUNT_PASSWORD=<password> node reload-create-account.js <email> <username>");
        process.exit(2);
    }

    const config = JSON.parse(fs.readFileSync(path.join(reloadDir, "Config", "config.json"), "utf8"));
    const functions = require(path.join(reloadDir, "structs", "functions.js"));

    await mongoose.connect(config.mongodb.database);
    const result = await functions.registerUser(null, username, email, password);

    if (result.status === 200) {
        // registerUser starts the userstats profile without awaiting it; give it a
        // moment to finish before we close the database connection.
        await new Promise((resolve) => setTimeout(resolve, 1500));
        await mongoose.disconnect();
        console.log(result.message);
        process.exit(0);
    }

    await mongoose.disconnect();
    console.error(result.message || "Unknown error while creating the account.");
    process.exit(1);
}

main().catch(async (err) => {
    console.error(err && err.message ? err.message : String(err));
    try { await mongoose.disconnect(); } catch (_) { /* ignore */ }
    process.exit(1);
});
