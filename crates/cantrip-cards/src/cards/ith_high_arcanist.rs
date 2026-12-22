use cantrip_api::*;
use cantrip_mechanics::{prevention, suspend, targets};
use cantrip_oracle as oracle;

/// "{T}: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by that creature this
/// turn" is Maze of Ith's ability, copied verbatim; the granted prevention is the one Maze of Ith grants. Suspend 4 for {W}{U}
/// (CR 702.62a) is the card's other way to be cast.
pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{W}{U}"), "Suspend 4\u{2014}{W}{U}"),
        ability(TAP, prevention::untap_target_and_prevent_combat_damage_to_and_by_it, "{T}: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by that creature this turn.")
            .targets(&[targets::ATTACKING_CREATURE]),
    ],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_TO_AND_BY],
    suspend: Some(SuspendDef { count: 4, cost: mana("{W}{U}") }),
    ..oracle::ITH_HIGH_ARCANIST
};
