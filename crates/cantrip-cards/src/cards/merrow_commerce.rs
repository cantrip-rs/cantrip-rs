use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your end step, untap all Merfolk you control." (CR 603.2, 701.26b): every Merfolk permanent the
/// ability's controller controls as it resolves, with no choice, untapped together. Only the controller's
/// permanents count, so an opponent's tapped Merfolk stays tapped. Kindred permanents with the subtype count (CR 308.2). The
/// subtype is read through the card's words, so a text-changing effect on the Commerce changes it (CR 612.2).
fn untap_all_merfolk_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let merfolk_word = g.words(item.object).subtype(Subtype::Merfolk);
    let merfolk: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(merfolk_word)).collect();
    g.untap_together(&merfolk);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_END_STEP, untap_all_merfolk_you_control, "At the beginning of your end step, untap all Merfolk you control.")],
    ..oracle::MERROW_COMMERCE
};
