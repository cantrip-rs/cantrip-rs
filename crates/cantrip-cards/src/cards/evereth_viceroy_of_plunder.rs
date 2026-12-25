use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets::filters, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to deal damage to each opponent?", "", "Pay {cost}", "Don't pay");

/// "Put a +1/+1 counter on Evereth. If the sacrificed permanent was a Treasure, Evereth gains lifelink until end of turn." The
/// sacrifice is the cost (CR 118.3), so the permanent sacrificed is read from the cost (CR 608.2h): it is gone when this resolves,
/// and its last-known characteristics still say whether it was a Treasure.
fn counter_and_lifelink_if_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed: Vec<ObjectId> = g.history().ability_cost_objects(item.serial, CostPart(0)).collect();
    let treasure = sacrificed.iter().any(|&id| g.chars(id).has_subtype(Subtype::Treasure));
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    if treasure {
        effects::this_gains_until_end_of_turn(g, item, Keyword::Lifelink)?;
    }
    Ok(())
}

/// "When you do, Evereth deals damage equal to its power to each opponent." Its power is what it was as it died (CR 113.7a,
/// 608.2h), and each opponent of its controller is dealt that damage (CR 120.3).
fn deal_its_power_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = fight::damage_equal_to_power(g, item.object);
    effects::damage_each_opponent(g, item, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            sacrifice(1, filters::another_creature_or_artifact),
            counter_and_lifelink_if_treasure,
            "Sacrifice another creature or artifact: Put a +1/+1 counter on Evereth. If the sacrificed permanent was a Treasure, Evereth gains lifelink until end of turn. Activate only as a sorcery.",
        )
        .sorcery_speed(),
        triggered(
            triggers::THIS_DIES,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}{B/R}"), &PAY),
            "When Evereth dies, you may pay {1}{B/R}. When you do, Evereth deals damage equal to its power to each opponent.",
        ),
    ],
    delayed: &[delayed_trigger(deal_its_power_to_each_opponent, "When you do, Evereth deals damage equal to its power to each opponent.")],
    ..oracle::EVERETH_VICEROY_OF_PLUNDER
};
