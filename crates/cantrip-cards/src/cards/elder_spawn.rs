use cantrip_api::*;
use cantrip_mechanics::{combat, effects, select, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, unless you sacrifice an Island, sacrifice this creature and it deals 6 damage to you." (CR 608.2, 120.3, 701.21a).
fn unless_sacrifice_island_sacrifice_creature(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    const RULE: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Island)]).called("Island");
    let paid = effects::may_sacrifice(g, item.controller, item.object, RULE)?;
    g.end_sentence();
    if paid.is_empty() {
        g.sacrifice(item.controller, &[item.object]);
        g.end_sentence();
        g.damage_together(&[(item.object, Target::Player(item.controller), 6)]);
        g.end_sentence();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            unless_sacrifice_island_sacrifice_creature,
            "At the beginning of your upkeep, unless you sacrifice an Island, sacrifice this creature and it deals 6 damage to you.",
        ),
    ],
    block_rules: &[combat::cant_be_blocked_by_color::<{ Color::Red as u8 }>],
    ..oracle::ELDER_SPAWN
};
