use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY_TO_SWEEP: Question = Question::new(
    "PayToSweep",
    "pay {cost} to deal 3 damage to each nonwhite creature?",
    "Oros dealt combat damage to a player",
    "Pay {cost}",
    "Don't",
)
.no_default();

/// "Whenever Oros deals combat damage to a player, you may pay {2}{W}. If you do, Oros deals 3 damage to each nonwhite creature" (CR
/// 608.2d, 118.12): its controller is asked whether to pay as the ability resolves, and the damage is dealt only if they did. The
/// creatures are those on the battlefield as the damage is dealt (CR 608.2h); Oros itself is white, so it is not dealt any.
fn pay_to_deal_three_to_nonwhite_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{W}"), &PAY_TO_SWEEP)? {
        return Ok(());
    }
    let hits: Vec<(ObjectId, Target, u32)> = {
        let q: &dyn Query = g;
        let white = q.words(item.object).color(Color::White);
        q.state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| q.chars(id).is(CardType::Creature) && !q.chars(id).colors.has(white))
            .map(|id| (item.object, Target::Object(id), 3))
            .collect()
    };
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        pay_to_deal_three_to_nonwhite_creatures,
        "Whenever Oros deals combat damage to a player, you may pay {2}{W}. If you do, Oros deals 3 damage to each nonwhite creature.",
    )],
    ..oracle::OROS_THE_AVENGER
};
