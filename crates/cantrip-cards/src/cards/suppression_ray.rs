use cantrip_api::*;
use cantrip_mechanics::{choose, effects, mana, select, targets};
use cantrip_oracle as oracle;

/// "Tap all creatures target player controls. You may pay any amount of {E}. If you do, choose up to that many creatures tapped this way.
/// Put a stun counter on each of them." (CR 107.14, 701.26a, 122.1d, 608.2d): a creature that was tapped already was not tapped this way.
fn tap_all_then_stun_up_to_the_energy_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let tapped: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && !g.obj(id).tapped).collect();
    g.tap_together(&tapped);
    g.end_sentence();
    let paid = effects::pay_any_energy(g, item)?;
    let rule = select::cards(select::up_to(paid));
    let chosen = choose::select(g, you, item.object, Purpose::PutCounters(CounterKind::Stun, 1), tapped, rule)?;
    let counters: Vec<(ObjectId, CounterKind, i32)> = chosen.into_iter().map(|id| (id, CounterKind::Stun, 1)).collect();
    g.add_counters_together(&counters);
    Ok(())
}

/// Orderly Plaza, the land on the other side (CR 712.9).
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_one_of(&[Color::White, Color::Blue]), "{T}: Add {W} or {U}.")],
    ..oracle::ORDERLY_PLAZA
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], tap_all_then_stun_up_to_the_energy_paid),
    back: Some(&BACK),
    ..oracle::SUPPRESSION_RAY
};
