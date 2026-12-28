use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever Galadriel enters or attacks, choose one" (CR 700.2a): one of the three modes is chosen as the ability goes on the stack, each
/// with the first-target rule of its own. A mode with no legal target for it cannot be chosen (CR 115.1, 601.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counters_on_target::<1>, "Put a +1/+1 counter on another target creature.").targets(&[targets::OTHER_CREATURE]),
    mode(tokens::create_a_food_token, "Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    mode(tokens::create_a_treasure, "Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
]);

pub static CARD: CardDef = CardDef {
    // CR 111.10a, 111.10b: the Treasure and Food tokens are made as the chosen mode resolves; a mode with a target puts its counter on
    // the target as it resolves (CR 122.1a, 608.2b).
    abilities: &[modal_triggered(
        THIS_ENTERS_OR_ATTACKS,
        &MODAL,
        "Whenever Galadriel enters or attacks, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on another target creature.\n\u{2022} Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")\n\u{2022} Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::GALADRIEL_GIFT_GIVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD, &tokens::TREASURE];
