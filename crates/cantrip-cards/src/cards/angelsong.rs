use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[
        prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn."),
    ],
    abilities: &[
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::ANGELSONG
};
