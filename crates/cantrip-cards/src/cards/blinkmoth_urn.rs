use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, source_is_untapped, triggers};
use cantrip_oracle as oracle;

/// "That player adds {C} for each artifact they control." (CR 106.4, 608.2h): the player whose first main phase began, whoever
/// controls the Urn, their artifacts counted as the ability resolves.
fn that_player_adds_colorless_for_each_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(who) = item.subject {
        let artifacts = artifacts_you_control(g, who);
        g.add_mana(who, Mana::C, artifacts as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_FIRST_MAIN_PHASE,
        that_player_adds_colorless_for_each_artifact,
        "At the beginning of each player's first main phase, if this artifact is untapped, that player adds {C} for each artifact they control.",
    )
    .condition(source_is_untapped)
    .produces_mana()],
    ..oracle::BLINKMOTH_URN
};
