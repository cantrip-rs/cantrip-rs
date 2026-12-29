use cantrip_api::*;
use cantrip_mechanics::{history, lands, library, triggers, undying};
use cantrip_oracle as oracle;

/// "Exile the top X cards of your library, where X is their total power. You may play those cards this turn." (CR 508.1,
/// 608.2h, 601.3): "those" are the Wraiths declared as attackers this combat, a Wraith as each was declared; their power is
/// read as the ability resolves, or as each last existed if it has left the battlefield (the ruling). A Wraith put onto the
/// battlefield attacking was never declared (CR 508.4). A total below zero is zero (CR 107.1b).
fn exile_by_their_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let wraith = g.words(item.object).subtype(Subtype::Wraith);
    let attackers: Vec<ObjectId> = history::this_combat(g)
        .iter()
        .filter_map(|r| match r.event {
            Event::Attacks { attacker, known, .. } if r.active == you && (Attacked { attacker, known }).chars(g).has_subtype(wraith) => Some(attacker),
            _ => None,
        })
        .collect();
    let total: i32 = attackers.into_iter().map(|id| g.chars(id).power.map_or(0, i32::from)).sum();
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    library::exile_top_may_play(g, you, total.max(0) as usize, you, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Wraith) }>),
            exile_by_their_power,
            "Whenever you attack with one or more Wraiths, exile the top X cards of your library, where X is their total power. You may play those cards this turn.",
        )
        .once_per_batch(),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::WITCH_KING_SKY_SCOURGE
};
