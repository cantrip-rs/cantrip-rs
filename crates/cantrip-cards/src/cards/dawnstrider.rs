use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}").and(TAP).and(discard_cards(1)), prevention::all_combat_damage_listed_first_this_turn,
        "{G}, {T}, Discard a card: Prevent all combat damage that would be dealt this turn.")],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::DAWNSTRIDER
};
