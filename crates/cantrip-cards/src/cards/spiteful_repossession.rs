use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, tokens};
use cantrip_oracle as oracle;

/// "Spiteful Repossession deals damage to each opponent who controls more lands than you equal to the difference. Then create a
/// number of Treasure tokens equal to the damage dealt this way" (CR 120.3, 120.4b, 111.10): each opponent with more lands than
/// you is dealt the difference, all together (CR 120.3), and the Treasures are the damage those hits actually dealt.
fn damage_opponents_with_more_lands_then_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mine = lands_you_control(g, item.controller) as i64;
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut hits: Vec<(ObjectId, Target, u32)> = Vec::new();
    for opponent in opponents {
        let difference = lands_you_control(g, opponent) as i64 - mine;
        if difference > 0 {
            hits.push((item.object, Target::Player(opponent), difference as u32));
        }
    }
    let dealt: u32 = g.damage_together(&hits).into_iter().sum();
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, dealt, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], damage_opponents_with_more_lands_then_treasures),
    ..oracle::SPITEFUL_REPOSSESSION
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
