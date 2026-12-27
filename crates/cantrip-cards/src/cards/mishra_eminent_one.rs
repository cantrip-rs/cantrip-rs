use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

fn create_mishras_warform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g
        .copiable_values(artifact)
        .named("Mishra's Warform")
        .sized(4, 4)
        .with_subtype(g.words(item.object).subtype(Subtype::Construct))
        .with_type(CardType::Artifact)
        .with_type(CardType::Creature);
    copy::create_token_copy_with_haste_sacrificed_at_end_step(g, item, values, Duration::EndOfTurn, 0)
}

/// The token is a copy of the artifact except for its name, its size and that it is also a Construct, an artifact and a creature (CR 707.9b),
/// all of which a copy of the token has. Haste until end of turn and the sacrifice are not copiable (CR 603.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        create_mishras_warform,
        "At the beginning of combat on your turn, create a token that's a copy of target noncreature artifact you control, except its name is Mishra's Warform and it's a 4/4 Construct artifact creature in addition to its other types. It gains haste until end of turn. Sacrifice it at the beginning of the next end step.",
    )
    .targets(&[target(targets::noncreature_artifact_you_control)])],
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::MISHRA_EMINENT_ONE
};
