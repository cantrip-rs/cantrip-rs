use cantrip_api::*;
use cantrip_mechanics::{graveyards, library::object_names};
use cantrip_oracle as oracle;

const NAME: &str = "Rite of Flame";

/// "Add {R}{R}, then add {R} for each card named Rite of Flame in each graveyard." The count is made after the first
/// addition, once, as the spell resolves (CR 608.2c, 608.2h), so the spell itself - still on the stack until the end of
/// its resolution - is not among the cards (CR 608.2n). A card counts if one of its names, as it has them in the
/// graveyard, is Rite of Flame (CR 201.2a). "Named Rite of Flame" names cards, not the object the text is on (CR 201.5
/// is only about that), so it is the fixed name whatever this spell is called: a copy of it under another name, or
/// another spell given this text, still counts cards named Rite of Flame.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 2);
    let named = graveyards::cards_in_graveyards(g.state())
        .filter(|&card| object_names(g, card).contains(&NAME))
        .count() as u32;
    g.add_mana(item.controller, Mana::R, named);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::RITE_OF_FLAME };
