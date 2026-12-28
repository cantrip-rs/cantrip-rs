use cantrip_api::*;
use cantrip_mechanics::{amass, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Goblin, Orc, or Pirate" (CR 115.1, 205.3m): a permanent with any of the three creature types, a creature or not,
/// each word read through the text of this card (CR 612.2).
fn goblin_orc_or_pirate(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_subtype::<{ lands::sub(Subtype::Goblin) }>(q, asker, t)
        || targets::permanent_of_subtype::<{ lands::sub(Subtype::Orc) }>(q, asker, t)
        || targets::permanent_of_subtype::<{ lands::sub(Subtype::Pirate) }>(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{U}"), effects::target_creature_cant_be_blocked_this_turn, "{2}{U}: Target Goblin, Orc, or Pirate can't be blocked this turn.")
            .targets(&[target(goblin_orc_or_pirate)]),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            amass::amass_orcs::<3>,
            "Whenever this creature deals combat damage to a player, amass Orcs 3.",
        ),
    ],
    ..oracle::CORSAIRS_OF_UMBAR
};
