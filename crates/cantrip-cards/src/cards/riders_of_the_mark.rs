use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

fn attacked_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.attacked_this_turn(asker.source)
}

/// "Return it to its owner's hand. If you do, create a number of 1/1 white Human Soldier creature tokens equal to its
/// toughness." (CR 608.2c, 118.12, 608.2h): "if you do" asks whether it was returned, wherever it went instead (a commander);
/// one that left before can't be (CR 400.7, the ruling). The toughness is the one it last had on the battlefield (the
/// ruling), and below 0 counts as none (CR 107.1b).
fn return_it_then_create_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let riders = item.object;
    let returned = effects::moved_this_way(g, &[riders], |g| {
        g.return_to_hand(&[riders]);
    });
    g.end_sentence();
    let soldiers = if returned.is_empty() { 0 } else { g.chars(riders).toughness.unwrap_or(0).max(0) as u32 };
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, soldiers)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_creature_type::<{ lands::sub(Subtype::Human) }>],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        return_it_then_create_soldiers,
        "At the beginning of your end step, if this creature attacked this turn, return it to its owner's hand. If you do, create a number of 1/1 white Human Soldier creature tokens equal to its toughness.",
    )
    .condition(attacked_this_turn)],
    ..oracle::RIDERS_OF_THE_MARK
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
