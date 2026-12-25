use cantrip_api::*;
use cantrip_mechanics::{evoke, prevention, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{W}")), "Evoke {W}")],
    abilities: &[
        evoke::sacrifice_trigger("When Dawnfluke enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, prevention::prevent_the_next_damage_to_first_target::<3>, "When this creature enters, prevent the next 3 damage that would be dealt to any target this turn.")
            .targets(&[targets::ANY]),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("prevent the next 3 damage that would be dealt to any target this turn.")],
    ..oracle::DAWNFLUKE
};
