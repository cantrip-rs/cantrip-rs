use cantrip_api::*;
use cantrip_mechanics::effects::creatures_on_the_battlefield;
use cantrip_oracle as oracle;

/// Destroys at once (CR 701.8a, 101.4) every creature on the battlefield, whoever controls it, that is a Dragon (or, with
/// `dragons` false, is not one) as the spell resolves (CR 608.2c): its creature types read through the layers, so a
/// changeling is a Dragon (CR 702.73a) and a creature that gained or lost the type counts as it is then (CR 613.1d), and
/// "Dragon" read through the spell's own words, so a text-changing effect on it changes which creatures each mode
/// destroys (CR 612.1, 612.2). Indestructible and regeneration are the verb's business.
fn destroy_creatures(g: &mut dyn Game, item: &StackItem, dragons: bool) {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let doomed: Vec<ObjectId> =
        creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).has_subtype(dragon) == dragons).collect();
    g.destroy_all(&doomed);
}

/// "Destroy all Dragon creatures."
fn destroy_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_creatures(g, item, true);
    Ok(())
}

/// "Destroy all non-Dragon creatures."
fn destroy_non_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_creatures(g, item, false);
    Ok(())
}

/// "Choose one —": the mode is chosen as the spell is cast (CR 700.2a, 601.2b).
static MODAL: ModalDef = modes(&[
    mode(destroy_dragons, "Destroy all Dragon creatures."),
    mode(destroy_non_dragons, "Destroy all non-Dragon creatures."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CRUX_OF_FATE };
