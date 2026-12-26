use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_mechanics::triggers::YOU_GAIN_LIFE;
use cantrip_oracle as oracle;

// --- The emblem ---------------------------------------------------------------------------------------------------

/// "Creatures you control get +2/+2" (layer 7c), from the command zone (CR 114.4).
fn creatures_you_control(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    view.state().obj(affected).controller == view.state().obj(source).controller && chars.is(CardType::Creature)
}

fn plus_two_plus_two(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    // CR 613.4b: a modifier only reaches something that has power and toughness to modify.
    chars.power = chars.power.map(|v| v + 2);
    chars.toughness = chars.toughness.map(|v| v + 2);
}

pub static EMBLEM: CardDef = CardDef {
    name: "Ajani Resolute emblem",
    has_cost: false,
    statics: &[static_ability(Layer::PtModify, creatures_you_control, plus_two_plus_two, "Creatures you control get +2/+2.")],
    text: "Creatures you control get +2/+2.",
    ..CardDef::BLANK
};

/// \u{2212}10: "You get an emblem with \"Creatures you control get +2/+2.\""
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOU_GAIN_LIFE, cantrip_mechanics::effects::put_loyalty_counter_on_this, "Whenever you gain life, put a loyalty counter on Ajani."),
        ability(loyalty(0), effects::gain_life_amount::<1>, "0: You gain 1 life."),
        ability(
            loyalty(-4),
            tokens::create_an_ajanis_pridemate,
            "\u{2212}4: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with \"Whenever you gain life, put a +1/+1 counter on this token.\"",
        ),
        ability(loyalty(-10), emblem, "\u{2212}10: You get an emblem with \"Creatures you control get +2/+2.\""),
    ],
    ..oracle::AJANI_RESOLUTE
};

pub static EXTRA: &[&CardDef] = &[&tokens::AJANIS_PRIDEMATE, &EMBLEM];
