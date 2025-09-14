use scrypto::prelude::*;
#[derive(ScryptoSbor)]
pub struct DEXOrganizerInitializationInput {
    
}
#[derive(ScryptoSbor)]
pub struct DEXOrganizerInitializationOutput {
    pub component: Global<super::dex_organizer::dex_organizer::DEXOrganizer>
}
#[derive(ScryptoSbor, Clone)]
pub struct Setting {
    pub key: String,
    pub value: String
}
#[derive(ScryptoSbor, Clone)]
pub struct Settings {
    pub items: Vec<Setting>
}
impl Settings {
    pub fn get_setting(&self, key: String) -> Option<Setting> {
        for i in 0..self.items.len() {
            if self.items[i].key == key {
                return Some(self.items[i].clone());
            }
        }
        return None;
    }
}
#[derive(ScryptoSbor)]
pub struct SetSettingsInput {
    pub settings: Settings
}
#[derive(ScryptoSbor)]
pub struct SetSettingsOutput {
    
}
#[derive(ScryptoSbor)]
pub struct GetSettingsInput {
    pub settings_keys: Vec<String>
}
#[derive(ScryptoSbor)]
pub struct GetSettingsOutput {
    pub settings: Settings
}
#[derive(ScryptoSbor)]
pub struct RemoveSettingsInput {
    pub settings_keys: Vec<String>
}
#[derive(ScryptoSbor)]
pub struct RemoveSettingsOutput {
    pub result: bool
}
#[derive(ScryptoSbor)]
pub struct GetAllSettingsInput {
    
}
#[derive(ScryptoSbor)]
pub struct GetAllSettingsOutput {
    pub settings: Settings
}



// #[derive(ScryptoSbor, Clone)]
// pub struct LiquidityPool {
//     pub pool_name: String
// }
// #[derive(ScryptoSbor, Clone)]
// pub struct LiquidityPools {
//     pub items: Vec<LiquidityPool>
// }
// impl LiquidityPools {
//     pub fn get_by_name(&self, pool_name: String) -> Option<LiquidityPool> {
//         for i in 0..self.items.len() {
//             if self.items[i].pool_name == pool_name {
//                 return Some(self.items[i].clone());
//             }
//         }
//         return None;
//     }
// }
// #[derive(ScryptoSbor)]
// pub struct GetLiquidityPoolsInput {
//     pub liquidity_pools_names: Vec<String>
// }
// #[derive(ScryptoSbor)]
// pub struct GetLiquidityPoolsOutput {
//     pub liquidity_pools: LiquidityPools
// }
// #[derive(ScryptoSbor)]
// pub struct GetAllLiquidityPoolsInput {
    
// }
// #[derive(ScryptoSbor)]
// pub struct GetAllLiquidityPoolsOutput {
//     pub liquidity_pools: LiquidityPools
// }