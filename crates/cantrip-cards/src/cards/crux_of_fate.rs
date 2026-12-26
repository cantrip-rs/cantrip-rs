use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Destroy all Dragon creatures" (CR 701.8a, 608.2c, 101.4): every creature on the battlefield, whoever controls it, that is a Dragon as
/// the spell resolves, destroyed at once: its creature types read through the layers, so a changeling is a Dragon (CR 702.73a), and
/// "Dragon" read through the spell's own words, so a text-changing effect on it changes which creatures it destroys (CR 612.1, 612.2).
fn destroy_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let doomed: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).has_subtype(dragon)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Choose one —": the mode is chosen as the spell is cast (CR 700.2a, 601.2b).
static MODAL: ModalDef = modes(&[
    mode(destroy_dragons, "Destroy all Dragon creatures."),
    mode(effects::destroy_all_creatures_not_of_subtype::<{ lands::sub(Subtype::Dragon) }>, "Destroy all non-Dragon creatures."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CRUX_OF_FATE };
