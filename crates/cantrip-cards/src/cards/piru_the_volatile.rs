use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice Piru unless you pay {R}{W}{B}." (CR 118.12a, 701.21a)
fn sacrifice_unless_pay_rwb(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{R}{W}{B}"))
}

/// "It deals 7 damage to each nonlegendary creature." (CR 120.3, 608.2h): one event, dealt by Piru as it last existed, so
/// its lifelink works (its ruling).
fn deal_7_to_each_nonlegendary_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, 7, |g, id| !g.chars(id).supertypes.legendary);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, sacrifice_unless_pay_rwb, "At the beginning of your upkeep, sacrifice Piru unless you pay {R}{W}{B}."),
        triggered(triggers::THIS_DIES, deal_7_to_each_nonlegendary_creature, "When Piru dies, it deals 7 damage to each nonlegendary creature."),
    ],
    ..oracle::PIRU_THE_VOLATILE
};
