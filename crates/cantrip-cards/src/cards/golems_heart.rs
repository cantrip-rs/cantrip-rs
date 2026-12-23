use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an artifact spell" (CR 603.2): any player's artifact spell, the ability's controller's included.
fn when_player_casts_artifact_spell(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    triggers::player_casts_spell_of_type(q, event, CardType::Artifact)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, when_player_casts_artifact_spell),
        effects::may_gain_1_life,
        "Whenever a player casts an artifact spell, you may gain 1 life.",
    )],
    ..oracle::GOLEMS_HEART
};
