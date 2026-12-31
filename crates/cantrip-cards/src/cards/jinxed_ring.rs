use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever a nontoken permanent is put into your graveyard from the battlefield" (CR 603.10a): the permanent that left
/// is the trigger's subject. Tokens never reach a graveyard, but they are excluded all the same.
fn nontoken_permanent_put_into_your_graveyard_from_the_battlefield(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. }
            if *from == Zone::BATTLEFIELD && *to == Zone::graveyard(me.controller) && !q.obj(*new).token =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, nontoken_permanent_put_into_your_graveyard_from_the_battlefield),
            effects::source_deals_one_to_controller,
            "Whenever a nontoken permanent is put into your graveyard from the battlefield, this artifact deals 1 damage to you.",
        ),
        ability(sacrifice(1, targets::filters::creature), effects::target_player_gains_control_of_this, "Sacrifice a creature: Target opponent gains control of this artifact. (This effect lasts indefinitely.)")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::JINXED_RING
};
