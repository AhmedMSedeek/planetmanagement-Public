use scrypto::prelude::*;
use crate::treasury::custom_types::*;
#[blueprint]
mod treasury {
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_sim1nfzf2h73frult99zd060vfcml5kncq3mxpthusm9lkglvhsr0guahy");     // simulator
    const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_tdx_2_1n27zep64hxn9vk3305ss0l4h9flewrjwrt9p0ymxenftyvut2qp8yx");   // Stokenet
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_rdx1nt7gaavvst4z23xrutzqc6xtqttn59k86src9tkwgdd86shaw08hnp");      // mainnet
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!(PACKAGE_OWNER_BADGE);        // dynamic, not currently working
    
    const DAPP_DEFINITION_ACCOUNT: Global<Account> = global_component!(
        Account,
        // "account_sim1c956qr3kxlgypxwst89j9yf24tjc7zxd4up38x37zr6q4jxdx9rhma"  // simulator
        "account_tdx_2_128ly7s6494uasmggf9rxy6th2e6zu53hj7p0uxgq2ucdmzf43gqkus"  // Stokenet
        // "account_rdx12xjdx9ntkjl60r7fuv9az8uzmad0d05mqmjstrpkpvtcew87crahw6"  // mainnet
    );

    enable_function_auth! {
        new => rule!(require(PACKAGE_OWNER_BADGE_RESOURCE_MANAGER.address()));
    }
    enable_method_auth! {
        methods { 
            deposit => PUBLIC;
            withdraw => restrict_to: [OWNER];
        }
    }
    struct Treasury {
        pub dapp_definition: ComponentAddress,
        pub component_address: ComponentAddress,
        pub vaults: Vec<Vault>
    }
    impl Treasury {
        pub fn new(_input: TreasuryInitializationInput) -> TreasuryInitializationOutput {
            let (address_reservation, component_address) = Runtime::allocate_component_address(Treasury::blueprint_id());
            let component = Treasury {
                dapp_definition: DAPP_DEFINITION_ACCOUNT.address(),
                component_address: component_address,
                vaults: vec![]
            }
            .instantiate()
            .prepare_to_globalize(OwnerRole::Updatable(rule!(require(PACKAGE_OWNER_BADGE_RESOURCE_MANAGER.address()))))
            .metadata(metadata! (
                roles {
                    metadata_locker => OWNER;
                    metadata_locker_updater => OWNER;
                    metadata_setter => OWNER;
                    metadata_setter_updater => OWNER;
                },
                init {
                    "dapp_definition" => DAPP_DEFINITION_ACCOUNT.address(), updatable;
                }
            ))
            .with_address(address_reservation)
            .globalize();
            let output = TreasuryInitializationOutput {
                component: component
            };
            return output;
        }
        pub fn deposit(&mut self, mut input: DepositInput) -> DepositOutput {
            while input.tokens.len() > 0 {
                let input_bucket = input.tokens.remove(0);
                let mut vault_index: Option<usize> = None;
                for i in 0..self.vaults.len() {
                    if self.vaults[i].resource_address() == input_bucket.resource_address() {
                        vault_index = Some(i);
                    }
                }
                if vault_index.is_none() {
                    self.vaults.push(Vault::with_bucket(input_bucket));
                }
                else {
                    self.vaults[vault_index.unwrap()].put(input_bucket);
                }
            }
            let output = DepositOutput {

            };
            return output;
        }
        pub fn withdraw(&mut self, input: WithdrawInput) -> WithdrawOutput {
            
            let mut output = WithdrawOutput {
                tokens: vec![]
            };
            let mut vault_index: Option<usize> = None;
            for i in 0..input.required_tokens.len() {
                for x in 0..self.vaults.len() {
                    if input.required_tokens[i].token_address == self.vaults[x].resource_address() {
                        vault_index = Some(x);
                    }
                }
                if vault_index.is_none() {
                    panic!("required token not found, Resource Address: {:?}", input.required_tokens[i].token_address);
                }
                output.tokens.push(self.vaults[vault_index.unwrap()].take(input.required_tokens[i].amount));
            }
            return output;
        }
    }
}