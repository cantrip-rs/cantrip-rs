use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_opponents_creatures, CREATURES_YOU_CONTROL_GET_PLUS_ONE};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "{2}{W}{B}: Exile target card from an opponent's graveyard. If it was a creature card, you create a 1/1 white and black Spirit
/// creature token with flying." The card's type is read before it leaves the graveyard (CR 400.7, 608.2h); the token is made for
/// the ability's controller, and only if the card was a creature card (CR 111.1). With the target illegal as it resolves the
/// ability does nothing (CR 608.2b).
fn exile_and_make_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.chars(card).is(CardType::Creature);
    g.exile(card);
    if creature {
        tokens::create(g, item.controller, &tokens::WHITE_BLACK_FLYING_SPIRIT, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        // "Creatures you control get +1/+1." (CR 613.4c), the same static as Glorious Anthem.
        CREATURES_YOU_CONTROL_GET_PLUS_ONE,
        // "Creatures your opponents control get -1/-1." (CR 613.4c): the opponents' creatures, none that its controller controls.
        static_ability(Layer::PtModify, your_opponents_creatures, plus_pt::<-1, -1>, "Creatures your opponents control get -1/-1."),
    ],
    abilities: &[ability(cost("{2}{W}{B}"), exile_and_make_a_spirit, "{2}{W}{B}: Exile target card from an opponent's graveyard. If it was a creature card, you create a 1/1 white and black Spirit creature token with flying.")
        .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD])],
    ..oracle::ETHEREAL_ABSOLUTION
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
