use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::{effects, targets, tokens, untapped_artifact_you_control};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "Pay",
    "pay {X}?",
    "Pay any amount of mana to look at that many cards from the top of your library.",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

fn create_a_powerstone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped_powerstone(g, item.controller)
}

/// "Pay any amount of mana. Look at that many cards from the top of your library, then put one of those cards into your hand and the
/// rest on the bottom of your library in a random order" (CR 107.3, 608.2d): the amount is chosen and paid as this resolves. With
/// none paid no card is looked at.
fn pay_and_look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let paid = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}"), PayX::ANY, &PAY_X)?.unwrap_or(0);
    if paid > 0 {
        library::look_at_top(g, you, item.object, paid as usize, (1, 1), false, |_| true, Rest::BottomRandom)?;
    }
    Ok(())
}

fn make_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Karn, Living Legacy emblem",
    has_cost: false,
    abilities: &[ability(
        Cost::tap_untapped(1, untapped_artifact_you_control),
        effects::damage_first_target::<1>,
        "Tap an untapped artifact you control: This emblem deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])
    .from(ZoneKind::Command)],
    text: "Tap an untapped artifact you control: This emblem deals 1 damage to any target.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), create_a_powerstone, "+1: Create a tapped Powerstone token."),
        ability(
            loyalty(-1),
            pay_and_look,
            "\u{2212}1: Pay any amount of mana. Look at that many cards from the top of your library, then put one of those cards into your hand and the rest on the bottom of your library in a random order.",
        ),
        ability(
            loyalty(-7),
            make_emblem,
            "\u{2212}7: You get an emblem with \"Tap an untapped artifact you control: This emblem deals 1 damage to any target.\"",
        ),
    ],
    ..oracle::KARN_LIVING_LEGACY
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE, &EMBLEM];
