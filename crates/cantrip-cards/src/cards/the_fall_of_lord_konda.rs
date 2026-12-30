use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls with mana value 4 or greater" (CR 115.1, 202.3).
fn opponents_creature_with_mana_value_4_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_with_mana_value_at_least::<4>(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

/// "Each player gains control of all permanents they own" (CR 108.3): tokens too.
fn each_player_gains_control_of_all_they_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_gains_control_of_those_they_own(g, item, |_, _| true)
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::draw_a_card, "When this creature dies, draw a card.")],
    ..oracle::FRAGMENT_OF_KONDA
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::exile_first_target, "I \u{2014} Exile target creature an opponent controls with mana value 4 or greater.")
            .targets(&[target(opponents_creature_with_mana_value_4_or_greater)]),
        chapter(2, each_player_gains_control_of_all_they_own, "II \u{2014} Each player gains control of all permanents they own."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::THE_FALL_OF_LORD_KONDA
};
