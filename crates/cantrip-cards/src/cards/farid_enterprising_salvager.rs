use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// A colorless artifact token named Scrap with no abilities, made by a custom token definition, not a predefined one. Farid's trigger creates it.
pub static SCRAP: CardDef = CardDef {
    name: "Scrap",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    ..CardDef::BLANK
};

fn make_scrap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SCRAP, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&SCRAP];

/// "Put a +1/+1 counter on Farid. It gains menace until end of turn." (CR 122.1, 611.2a): the counter, then menace.
fn counter_and_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    effects::this_gains_until_end_of_turn(g, item, Keyword::Menace)
}

/// "Discard a card, then draw a card." (CR 701.9a, 121.1): the one-card form of `discard_then_draw`.
fn discard_then_draw_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_then_draw(g, item, 1)
}

/// "Choose one" (CR 700.2): the mode is chosen as the ability is activated. Goad needs a creature target; the other two do not.
static MODAL: ModalDef = modes(&[
    mode(counter_and_menace, "Put a +1/+1 counter on Farid. It gains menace until end of turn."),
    mode(goad::goad_first_target, "Goad target creature.").targets(&[targets::CREATURE]),
    mode(discard_then_draw_one, "Discard a card, then draw a card."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONTOKEN_ARTIFACT_YOU_CONTROL_PUT_INTO_GRAVEYARD,
            make_scrap,
            "Whenever a nontoken artifact you control is put into a graveyard from the battlefield, create a colorless artifact token named Scrap.",
        ),
        modal_ability(
            cost("{1}{R}").and(sacrifice(1, targets::filters::artifact)),
            &MODAL,
            "{1}{R}, Sacrifice an artifact: Choose one \u{2014} \u{2022} Put a +1/+1 counter on Farid. It gains menace until end of turn. \u{2022} Goad target creature. \u{2022} Discard a card, then draw a card.",
        ),
    ],
    ..oracle::FARID_ENTERPRISING_SALVAGER
};
