use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat" (CR 508.1, 603.4):
/// the power each attacker has as it is declared. What a player attacked with doesn't change, so the "if" is asked only here
/// and not again as the ability resolves.
fn this_attacks_with_total_power_six(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let total: i32 = q.state().attackers.iter().map(|a| q.chars(a.id).power.map_or(0, i32::from)).sum();
    if total >= 6 { triggers::this_attacks(q, me.source, event) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, this_attacks_with_total_power_six),
            effects::venture_into_the_dungeon,
            "Pack tactics \u{2014} Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, venture into the dungeon.",
        ),
    ],
    ..oracle::INTREPID_OUTLANDER
};
