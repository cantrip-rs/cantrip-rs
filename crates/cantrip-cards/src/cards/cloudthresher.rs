use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{2}{G}{G}")), "Evoke {2}{G}{G}")],
    abilities: &[
        evoke::sacrifice_trigger("When Cloudthresher enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, effects::deals_to_each_creature_with_flying_and_each_player::<2>, "When this creature enters, it deals 2 damage to each creature with flying and each player."),
    ],
    ..oracle::CLOUDTHRESHER
};
