use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Another target permanent gains indestructible for as long as you control this creature." (CR 611.2b, 702.12): the duration
/// never starts if you no longer control it as this resolves, and once you lose control it has ended.
fn indestructible_while_you_control_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, permanent, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::WhileSourceControlled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        indestructible_while_you_control_this,
        "When this creature enters, another target permanent gains indestructible for as long as you control this creature.",
    )
    .targets(&[targets::OTHER_PERMANENT])],
    ..oracle::AEGIS_ANGEL
};
