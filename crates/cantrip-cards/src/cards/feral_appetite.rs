use cantrip_api::*;
use cantrip_mechanics::statics::{have_deathtouch, plus_pt};
use cantrip_mechanics::{lands, statics, targets, tokens};
use cantrip_oracle as oracle;

/// The Pest creature type that "Attacking Pests you control" names (CR 613.1f): both attacking-Pest statics below read it.
const PEST: u16 = lands::sub(Subtype::Pest);

/// "{1}{G}: Exile target card from a graveyard. If a creature card is exiled this way, create a 1/1 black and green Pest creature
/// token with "When this token dies, you gain 1 life."" The card's type is read before it leaves the graveyard (CR 400.7, 608.2h);
/// the token is made for the ability's controller, and only if the card was a creature card (CR 111.1). With the target illegal as
/// it resolves the ability does nothing (CR 608.2b).
fn exile_and_make_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.chars(card).is(CardType::Creature);
    g.exile(card);
    if creature {
        tokens::create(g, item.controller, &tokens::PEST, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        // "Attacking Pests you control have deathtouch." (CR 613.1f, layer 6), the Dark Leo & Shredder pattern for Ninjas.
        static_ability(
            Layer::Ability,
            statics::attacking_of_subtype_you_control::<PEST>,
            have_deathtouch,
            "Attacking Pests you control get +1/+0 and have deathtouch.",
        ),
        // "Attacking Pests you control get +1/+0." (CR 613.4c, layer 7c): the same attacking-subtype filter, in the P/T layer.
        static_ability(
            Layer::PtModify,
            statics::attacking_of_subtype_you_control::<PEST>,
            plus_pt::<1, 0>,
            "Attacking Pests you control get +1/+0 and have deathtouch.",
        )
        .continues(),
    ],
    abilities: &[ability(cost("{1}{G}"), exile_and_make_a_pest, "{1}{G}: Exile target card from a graveyard. If a creature card is exiled this way, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"")
        .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    ..oracle::FERAL_APPETITE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST];
