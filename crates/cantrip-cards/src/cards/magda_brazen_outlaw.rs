use cantrip_api::*;
use cantrip_mechanics::library::{search_to_battlefield, Find};
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Search your library for an artifact or Dragon card, put that card onto the battlefield, then shuffle."
fn tutor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    search_to_battlefield(g, player, item.object, Find::ONE, false, |q, c| {
        let chars = q.chars(c);
        chars.is(CardType::Artifact) || chars.has_subtype(dragon)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::TAPPED, triggers::subtype_you_control_becomes_tapped::<{ lands::sub(Subtype::Dwarf) }>), tokens::create_a_treasure, "Whenever a Dwarf you control becomes tapped, create a Treasure token."),
        ability(sacrifice(5, cantrip_mechanics::targets::filters::treasure), tutor, "Sacrifice five Treasures: Search your library for an artifact or Dragon card, put that card onto the battlefield, then shuffle."),
    ],
    statics: &[static_ability(Layer::PtModify, statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dwarf) }>, cantrip_mechanics::statics::plus_pt::<1, 0>, "Other Dwarves you control get +1/+0.")],
    ..oracle::MAGDA_BRAZEN_OUTLAW
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
