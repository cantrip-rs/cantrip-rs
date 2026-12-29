use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, reveal those cards, put one onto the battlefield tapped and the other
/// into your hand, then shuffle." (CR 701.23, 701.20, 701.24).
fn search_up_to_two_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_two_one_onto_battlefield_tapped_other_into_hand(g, item, select::basic_land_cards(select::up_to(2)))
}

/// "You may sacrifice a nontoken green creature rather than pay this spell's mana cost." (CR 118.9).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_up_to_two_basic_lands),
    ways: &[way(Cost::sacrifice(1, targets::filters::nontoken_creature_of_color::<{ cost_reduction::color(Color::Green) }>), ZoneKind::Hand, "Sacrifice a nontoken green creature")],
    ..oracle::FLARE_OF_CULTIVATION
};
