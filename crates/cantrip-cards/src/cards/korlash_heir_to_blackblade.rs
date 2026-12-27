use cantrip_api::*;
use cantrip_mechanics::{
    lands, library, regenerate,
    select::{Selection, subtype_card, up_to},
};
use cantrip_oracle as oracle;

const NAME: &str = "Korlash, Heir to Blackblade";

/// "Discard another card named Korlash, Heir to Blackblade" (CR 701.9a): a card of the activator's hand with that name (CR 201.2a).
/// Korlash is on the battlefield, so any such card is another.
fn card_named_korlash(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    library::object_names(q, card).contains(&NAME)
}

/// Up to two Swamp cards of the library, which enter the battlefield tapped (CR 701.23, 701.24), the library shuffled after.
const TWO_SWAMPS: Selection = Selection::of(up_to(2), &[subtype_card(Subtype::Swamp)]).called("Swamp");

/// "Search your library for up to two Swamp cards, put them onto the battlefield tapped, then shuffle." (CR 701.23b).
fn search_two_swamps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, TWO_SWAMPS, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate Korlash."),
        ability(
            discard(1, card_named_korlash),
            search_two_swamps,
            "Grandeur \u{2014} Discard another card named Korlash, Heir to Blackblade: Search your library for up to two Swamp cards, put them onto the battlefield tapped, then shuffle.",
        ),
    ],
    statics: &[characteristic_defining(Layer::PtDefine, lands::power_and_toughness_are_subtype_you_control::<{ lands::sub(Subtype::Swamp) }>, "Korlash's power and toughness are each equal to the number of Swamps you control.")],
    ..oracle::KORLASH_HEIR_TO_BLACKBLADE
};
