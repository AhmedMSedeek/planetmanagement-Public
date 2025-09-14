use scrypto::prelude::*;
use crate::dex_organizer::custom_types::*;
#[path = "../basic_data.rs"] mod basic_data;
#[blueprint]
mod dex_organizer {
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_sim1nfzf2h73frult99zd060vfcml5kncq3mxpthusm9lkglvhsr0guahy");     // simulator
    const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_tdx_2_1n27zep64hxn9vk3305ss0l4h9flewrjwrt9p0ymxenftyvut2qp8yx");   // Stokenet
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_rdx1nt7gaavvst4z23xrutzqc6xtqttn59k86src9tkwgdd86shaw08hnp");      // mainnet
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!(PACKAGE_OWNER_BADGE);    // dynamic, not currently working
    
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
            set_settings => restrict_to: [OWNER];
            get_settings => PUBLIC;
            remove_settings => restrict_to: [OWNER];
            get_all_settings => restrict_to: [OWNER];
            // get_liquidity_pools => PUBLIC;
            // get_all_liquidity_pools => restrict_to: [OWNER];
        }
    }
    struct DEXOrganizer {
        pub dapp_definition: ComponentAddress,
        pub component_address: ComponentAddress,
        pub settings: Settings
        // pub liquidity_pools: LiquidityPools
    }
    impl DEXOrganizer {
        pub fn new(_input: DEXOrganizerInitializationInput) -> DEXOrganizerInitializationOutput {
            let (address_reservation, component_address) = Runtime::allocate_component_address(DEXOrganizer::blueprint_id());
            let component = DEXOrganizer {
                dapp_definition: DAPP_DEFINITION_ACCOUNT.address(),
                component_address: component_address,
                // initial settings
                settings: Settings {
                    items: vec![
                        Setting { key: basic_data::SETTINGS_MAX_TOKENS_KEY.to_string(), value: "100".to_string() },
                        Setting { key: basic_data::SETTINGS_MAX_LIQUIDITY_PROVIDERS_KEY.to_string(), value: "100".to_string() },
                        Setting { key: basic_data::SETTINGS_MAX_RULES_KEY.to_string(), value: "50".to_string() },
                        Setting { key: basic_data::SETTINGS_LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER_KEY.to_string(), value: "10".to_string() },
                        Setting { key: basic_data::SETTINGS_PACKAGE_OWNER_FEE_PERCENTAGE.to_string(), value: "0.002".to_string() },
                        Setting { key: basic_data::SETTINGS_TREASURY_FEE_PERCENTAGE.to_string(), value: "0.002".to_string() }
                        // Setting { key: basic_data::SETTINGS_POOL_CREATION_FEE.to_string(), value: "25".to_string() }
                    ]
                }
                // liquidity_pools: LiquidityPools {
                //     items: vec![]
                // }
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
            let output = DEXOrganizerInitializationOutput {
                component: component
            };
            return output;
        }
        pub fn set_settings(&mut self, input: SetSettingsInput) -> SetSettingsOutput {
            let output = SetSettingsOutput {
                
            };
            for i in 0..input.settings.items.len() {
                crate::dex_organizer::dex_organizer_logic::set_setting(self, input.settings.items[i].clone());
            }
            return output;
        }
        pub fn get_settings(&mut self, input: GetSettingsInput) -> GetSettingsOutput {
            let mut output = GetSettingsOutput {
                settings: Settings {
                    items: vec![]
                }
            };
            for i in 0..input.settings_keys.len() {
                let setting = self.settings.get_setting(input.settings_keys[i].clone());
                if setting.is_some() {
                    output.settings.items.push(setting.unwrap());
                }
            }
            return output;
        }
        pub fn remove_settings(&mut self, input: RemoveSettingsInput) -> RemoveSettingsOutput {
            let mut result = true;
            for i in 0..input.settings_keys.len() {
                let internal_result= crate::dex_organizer::dex_organizer_logic::remove_setting(self, input.settings_keys[i].clone());
                if !internal_result {
                    result = false;
                }
            }
            let output = RemoveSettingsOutput {
                result: result
            };
            return output;
        }
        pub fn get_all_settings(&mut self, _input: GetAllSettingsInput) -> GetAllSettingsOutput {
            let output = GetAllSettingsOutput {
                settings: self.settings.clone()
            };
            return output;
        }
        // pub fn get_liquidity_pools(&mut self, input: GetLiquidityPoolsInput) -> GetLiquidityPoolsOutput {
        //     let mut output = GetLiquidityPoolsOutput {
        //         liquidity_pools: vec![]
        //     };
        //     for i in 0..input.items_pool_names.len() {
        //         let liquidity_pool = self.get_liquidity_pool(input.items_pool_names[i].clone());
        //         if liquidity_pool.is_some() {
        //             output.liquidity_pools.push(liquidity_pool.unwrap());
        //         }
        //     }
        //     return output;
        // }
        // pub fn get_all_liquidity_pools(&mut self, input: GetAllLiquidityPoolsInput) -> GetAllLiquidityPoolsOutput {
        //     let output = GetAllLiquidityPoolsOutput {
        //         liquidity_pools: self.liquidity_pools.clone()
        //     };
        //     return output;
        // }
    }
}