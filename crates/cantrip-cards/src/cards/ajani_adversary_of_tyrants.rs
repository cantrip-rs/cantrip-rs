use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static EMBLEM: CardDef = CardDef {
    name: "Ajani, Adversary of Tyrants emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        tokens::create_lifelink_cats::<3>,
        "At the beginning of your end step, create three 1/1 white Cat creature tokens with lifelink.",
    )],
    text: "At the beginning of your end step, create three 1/1 white Cat creature tokens with lifelink.",
    ..CardDef::BLANK
};

/// "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::plus_one_counter_on_each_target, "+1: Put a +1/+1 counter on each of up to two target creatures.")
            .targets(&[targets::CREATURE.between(0, 2)]),
        ability(
            loyalty(-2),
            effects::return_first_target_to_battlefield,
            "\u{2212}2: Return target creature card with mana value 2 or less from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD]),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"At the beginning of your end step, create three 1/1 white Cat creature tokens with lifelink.\"",
        ),
    ],
    ..oracle::AJANI_ADVERSARY_OF_TYRANTS
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM, &tokens::CAT_LIFELINK];
