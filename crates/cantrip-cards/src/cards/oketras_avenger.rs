use cantrip_api::*;
use cantrip_mechanics::{exert, prevention};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        prevention::all_to_this_this_turn,
        "You may exert this creature as it attacks. When you do, prevent all combat damage that would be dealt to it this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt to it this turn.")],
    ..oracle::OKETRAS_AVENGER
};
