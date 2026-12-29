use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to you this turn" (CR 615.1a, 615.3), whatever becomes of the Squire.
fn prevent_damage_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::Player(item.controller), 0, Shield::All);
    Ok(())
}

/// "Whenever damage that would be dealt to you is prevented" (CR 615.13): once for each prevention effect applied to one or more
/// simultaneous damage events, any prevention effect, with all that it prevented ("that many").
fn damage_to_you_prevented(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::DamagePrevented { target: Target::Player(player), amount, effect, .. } if player == me.controller => {
            Some(Fired { subject: Target::Player(player), data: [amount, effect] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, prevent_damage_to_you, "When this creature enters, prevent all damage that would be dealt to you this turn."),
        triggered(
            when_asked(EventMask::DAMAGE_PREVENTED, damage_to_you_prevented),
            effects::that_many_counters_on_self::<{ CounterKind::PlusOne as usize }>,
            "Whenever damage that would be dealt to you is prevented, put that many +1/+1 counters on this creature.",
        )
        .sums_per_subject()
        .batch_by_data(),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("prevent all damage that would be dealt to you this turn.")],
    ..oracle::SELFLESS_SQUIRE
};
