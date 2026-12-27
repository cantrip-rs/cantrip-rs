use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new("DealXDamage", "pay {X}?", "When you do, this creature deals X damage to any target", "Pay {cost}", "Don't pay").no_default();

/// "Create a Treasure token if this is the first or second time this ability has resolved this turn. Otherwise, you may pay {X}. When you
/// do, this creature deals X damage to any target." (CR 603.12, 608.2c): the resolutions of this ability of this creature, counted as it
/// resolves.
fn treasure_twice_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().resolutions(item) < 2 {
        return tokens::create_a_treasure(g, item);
    }
    effects::may_pay_x_then_when_you_do(g, item, &CARD, &PAY_X, Target::None)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        treasure_twice_then_damage,
        "Alliance \u{2014} Whenever another creature you control enters, create a Treasure token if this is the first or second time this ability has resolved this turn. Otherwise, you may pay {X}. When you do, this creature deals X damage to any target.",
    )],
    delayed: &[delayed_trigger(effects::damage_first_target_x, "When you do, this creature deals X damage to any target.").targets(&[targets::ANY])],
    ..oracle::ROSE_ROOM_TREASURER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
