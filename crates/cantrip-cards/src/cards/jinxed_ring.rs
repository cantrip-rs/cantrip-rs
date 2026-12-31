use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken permanent is put into your graveyard from the battlefield" (CR 603.10a): any permanent of yours that was no
/// token, whoever controlled it and the Ring itself included, and it is the trigger's subject.
fn nontoken_permanent_put_into_your_graveyard_from_the_battlefield(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let permanent = triggers::dying_into_your_graveyard(q, me, event, |q, id| !q.obj(id).token)?;
    Fired::about(Target::Object(permanent))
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
