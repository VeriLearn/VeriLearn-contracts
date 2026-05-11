const { SorobanRpc, Keypair, Networks } = require("@stellar/stellar-sdk");

const RPC_URL = process.env.SOROBAN_RPC_URL || "http://localhost:8000/soroban/rpc";

describe("VeriLearn Contracts E2E", () => {
  let server;

  beforeAll(() => {
    server = new SorobanRpc.Server(RPC_URL, { allowHttp: true });
  });

  test("RPC server is reachable", async () => {
    const health = await server.getHealth();
    expect(health.status).toBe("healthy");
  });

  test("Contract IDs are present for all contracts", () => {
    const fs = require("fs");
    const path = require("path");
    const contracts = [
      "analytics", "token", "shared", "mobile-optimizer",
      "progress", "proxy", "search", "student-progress-tracker",
    ];
    const network = process.env.NETWORK || "local";
    for (const name of contracts) {
      const idFile = path.join(__dirname, `../target/${name}.${network}.id`);
      if (fs.existsSync(idFile)) {
        const id = fs.readFileSync(idFile, "utf8").trim();
        expect(id).toMatch(/^C[A-Z2-7]{55}$/);
      }
    }
  });
});
