use cantrip_api::*;
use cantrip_mechanics::statics::{have_double_strike, have_haste, have_hexproof, have_trample, your_creatures};
use cantrip_mechanics::{fight, library, targets, tokens};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new("RevealToHand", "reveal it and put it into your hand?", "Only a creature card is. It stays on top of your library if you don't", "Reveal it", "Leave it");

/// "+1: Look at the top card of your library. If it's a creature card, you may reveal it and put it into your hand."
fn look_for_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_may_take(g, item, &REVEAL, |g, top| g.chars(top).is(CardType::Creature))?;
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

fn have_all_four(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_double_strike(view, source, chars);
    have_trample(view, source, chars);
    have_hexproof(view, source, chars);
    have_haste(view, source, chars);
}

pub static EMBLEM: CardDef = CardDef {
    name: "Domri Rade emblem",
    has_cost: false,
    statics: &[static_ability(Layer::Ability, your_creatures, have_all_four, "Creatures you control have double strike, trample, hexproof, and haste.")],
    text: "Creatures you control have double strike, trample, hexproof, and haste.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), look_for_a_creature, "+1: Look at the top card of your library. If it's a creature card, you may reveal it and put it into your hand."),
        ability(loyalty(-2), fight::first_target_fights_second, "\u{2212}2: Target creature you control fights another target creature.")
            .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN]),
        ability(loyalty(-7), emblem, "\u{2212}7: You get an emblem with \"Creatures you control have double strike, trample, hexproof, and haste.\""),
    ],
    ..oracle::DOMRI_RADE
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
