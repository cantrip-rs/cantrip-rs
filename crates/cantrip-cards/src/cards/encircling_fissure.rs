use cantrip_api::*;
use cantrip_mechanics::{awaken, prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt this turn by creatures target opponent controls." (CR 615.1, 611.2a), then awaken 2
/// (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_by_target_players_creatures_this_turn(g, item)?;
    awaken::awaken(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    ways: &[awaken::way(mana("{4}{W}"), "Awaken 2\u{2014}{4}{W}")],
    granted_preventions: &[
        prevention::COMBAT_DAMAGE_BY_CREATURES_TARGET_PLAYER_CONTROLS
            .text("Prevent all combat damage that would be dealt this turn by creatures target opponent controls."),
    ],
    ..oracle::ENCIRCLING_FISSURE
};
