use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, create_a_token_then_attach_this, equip_cost};
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Roll a d20. 1—9 | Create a 1/1 red Goblin creature token. 10—20 | Create a 1/1 red Goblin creature token, then attach this Equipment
/// to it" (CR 706.3, 701.3a).
fn roll_then_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => tokens::create(g, item.controller, &tokens::GOBLIN, 1).map(drop),
        10..=20 => create_a_token_then_attach_this(g, item, &tokens::GOBLIN),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature gets +1/+0 and has trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has trample.").continues(),
    ],
    abilities: &[
        equip_cost(cost("{1}{R}"), "Equip {1}{R}"),
        triggered(
            THIS_ENTERS,
            roll_then_goblin,
            "When this Equipment enters, roll a d20. 1\u{2014}9 | Create a 1/1 red Goblin creature token. 10\u{2014}20 | Create a 1/1 red Goblin creature token, then attach this Equipment to it.",
        ),
    ],
    ..oracle::GOBLIN_MORNINGSTAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
