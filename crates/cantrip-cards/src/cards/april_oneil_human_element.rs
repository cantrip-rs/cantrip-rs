use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an artifact, instant, or sorcery spell" (CR 601.2i, 603.2): any player's, read as the spell stands on
/// the stack; a spell of two of the types is one cast and one trigger.
fn a_player_casts_an_artifact_instant_or_sorcery_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::player_casts_an_instant_or_sorcery_spell(q, source, event)
        .or_else(|| triggers::player_casts_spell_of_type(q, event, CardType::Artifact))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_an_artifact_instant_or_sorcery_spell),
        tokens::create_mutagen,
        "Whenever a player casts an artifact, instant, or sorcery spell, you create a Mutagen token.",
    )],
    ..oracle::APRIL_ONEIL_HUMAN_ELEMENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::MUTAGEN];
