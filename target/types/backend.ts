/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/backend.json`.
 */
export type Backend = {
  "address": "2YsAx75x5ws4cmNj1fa4n639TpsgWfkjrAbKhkhrrvqL",
  "metadata": {
    "name": "backend",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Created with Anchor"
  },
  "instructions": [
    {
      "name": "approve",
      "discriminator": [
        69,
        74,
        217,
        36,
        115,
        117,
        97,
        76
      ],
      "accounts": [
        {
          "name": "multisigAccount",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  117,
                  116,
                  105,
                  115,
                  105,
                  103
                ]
              },
              {
                "kind": "account",
                "path": "multisig_account.authority",
                "account": "multisig"
              }
            ]
          }
        },
        {
          "name": "proposalAccount",
          "writable": true
        },
        {
          "name": "signer",
          "signer": true
        }
      ],
      "args": []
    },
    {
      "name": "createMultisig",
      "discriminator": [
        148,
        146,
        240,
        10,
        226,
        215,
        167,
        174
      ],
      "accounts": [
        {
          "name": "mutisigAccount",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  117,
                  116,
                  105,
                  115,
                  105,
                  103
                ]
              },
              {
                "kind": "account",
                "path": "payer"
              }
            ]
          }
        },
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "owners",
          "type": {
            "vec": "pubkey"
          }
        },
        {
          "name": "threshold",
          "type": "u8"
        }
      ]
    },
    {
      "name": "createProposal",
      "discriminator": [
        132,
        116,
        68,
        174,
        216,
        160,
        198,
        22
      ],
      "accounts": [
        {
          "name": "multisigAccount",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  117,
                  116,
                  105,
                  115,
                  105,
                  103
                ]
              },
              {
                "kind": "account",
                "path": "multisig_account.authority",
                "account": "multisig"
              }
            ]
          }
        },
        {
          "name": "proposalAccount",
          "writable": true,
          "signer": true
        },
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "programId",
          "type": "pubkey"
        },
        {
          "name": "accounts",
          "type": {
            "vec": {
              "defined": {
                "name": "cpiAccounts"
              }
            }
          }
        },
        {
          "name": "data",
          "type": "bytes"
        }
      ]
    },
    {
      "name": "execute",
      "discriminator": [
        130,
        221,
        242,
        154,
        13,
        193,
        189,
        29
      ],
      "accounts": [
        {
          "name": "multisigAccount",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  109,
                  117,
                  116,
                  105,
                  115,
                  105,
                  103
                ]
              },
              {
                "kind": "account",
                "path": "multisig_account.authority",
                "account": "multisig"
              }
            ]
          }
        },
        {
          "name": "proposalAccount",
          "writable": true
        }
      ],
      "args": []
    }
  ],
  "accounts": [
    {
      "name": "multisig",
      "discriminator": [
        224,
        116,
        121,
        186,
        68,
        161,
        79,
        236
      ]
    },
    {
      "name": "proposal",
      "discriminator": [
        26,
        94,
        189,
        187,
        116,
        136,
        53,
        33
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "tooManyOwners",
      "msg": "Too many owners"
    },
    {
      "code": 6001,
      "name": "badThreshold",
      "msg": "Bad threshold"
    },
    {
      "code": 6002,
      "name": "tooManyAccounts",
      "msg": "Too many accounts in proposal"
    },
    {
      "code": 6003,
      "name": "instructionDataTooLarge",
      "msg": "Instruction data too large"
    },
    {
      "code": 6004,
      "name": "notOwner",
      "msg": "Signer not an owner"
    },
    {
      "code": 6005,
      "name": "alreadyApproved",
      "msg": "Already approved"
    },
    {
      "code": 6006,
      "name": "alreadyExecuted",
      "msg": "Already executed"
    },
    {
      "code": 6007,
      "name": "insufficientApprovals",
      "msg": "Insufficient approvals"
    },
    {
      "code": 6008,
      "name": "remainingAccountsMismatch",
      "msg": "Remaining accounts mismatch"
    },
    {
      "code": 6009,
      "name": "reentrancy",
      "msg": "try to cpi again in same contract"
    }
  ],
  "types": [
    {
      "name": "cpiAccounts",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pubkey",
            "type": "pubkey"
          },
          {
            "name": "isSigner",
            "type": "bool"
          },
          {
            "name": "isWritable",
            "type": "bool"
          }
        ]
      }
    },
    {
      "name": "multisig",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "authority",
            "type": "pubkey"
          },
          {
            "name": "owners",
            "type": {
              "vec": "pubkey"
            }
          },
          {
            "name": "threshold",
            "type": "u8"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "proposal",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "creator",
            "type": "pubkey"
          },
          {
            "name": "multisig",
            "type": "pubkey"
          },
          {
            "name": "programId",
            "type": "pubkey"
          },
          {
            "name": "accounts",
            "type": {
              "vec": {
                "defined": {
                  "name": "cpiAccounts"
                }
              }
            }
          },
          {
            "name": "data",
            "type": "bytes"
          },
          {
            "name": "approvals",
            "type": {
              "vec": "bool"
            }
          },
          {
            "name": "executed",
            "type": "bool"
          },
          {
            "name": "isExecuting",
            "type": "bool"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    }
  ]
};
