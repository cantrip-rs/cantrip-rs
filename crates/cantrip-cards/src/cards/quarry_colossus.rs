use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put target creature into its owner's library just beneath the top X cards of that library, where X is
/// the number of Plains you control" (CR 401.2, 400.3). X is counted as the ability resolves, of the land type
/// its text names (CR 612.2); with none the creature goes on top. Nothing if the target is no longer legal (CR 608.2b).
fn put_beneath_the_top_plains_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let plains = permanents_with_subtype_you_control(g, item.controller, g.words(item.object).subtype(Subtype::Plains));
    g.put_into_library(&[creature], LibraryPlace::FromTop(plains));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_beneath_the_top_plains_you_control,
        "When this creature enters, put target creature into its owner's library just beneath the top X cards of that library, where X is the number of Plains you control.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::QUARRY_COLOSSUS
};
