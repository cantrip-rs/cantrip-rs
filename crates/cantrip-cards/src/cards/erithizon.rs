use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks" about its defending player (CR 508.5): the player it attacks, the controller of the planeswalker or
/// the protector of the battle it attacks, who chooses the target.
fn this_attacks_a_defending_player(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defending, .. } if *attacker == source => Fired::about(Target::Player(*defending)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, this_attacks_a_defending_player),
        effects::plus_one_counter_on_target,
        "Whenever this creature attacks, put a +1/+1 counter on target creature of defending player's choice.",
    )
    .targets(&[targets::CREATURE])
    .subject_chooses_targets()],
    ..oracle::ERITHIZON
};
