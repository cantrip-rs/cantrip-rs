use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "An artifact or Artificer you control enters" (CR 603.6a, 205.3m): the entering permanent, under your control as it entered,
/// is an artifact or has the Artificer creature subtype. The artifact half is the one `artifact_you_control_enters` gives.
fn artifact_or_artificer_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && (q.chars(*new).is(CardType::Artifact) || q.chars(*new).has_subtype(q.words(me.source).subtype(Subtype::Artificer))) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

const ARTIFACT_OR_ARTIFICER_YOU_CONTROL_ENTERS: Trigger = when_asked(EventMask::ZONE_CHANGE, artifact_or_artificer_you_control_enters);

static PAY_QUESTION: Question = Question::new("PayMana", "pay {cost} to get two energy?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, you get {E}{E} (two energy counters)" (CR 118.12, 603.5, 107.14): the payment is made as the ability
/// resolves, and the energy is got only if it is made.
fn pay_one_for_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_QUESTION)? {
        g.change_energy(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ARTIFACT_OR_ARTIFICER_YOU_CONTROL_ENTERS,
            pay_one_for_two_energy,
            "Whenever an artifact or Artificer you control enters, you may pay {1}. If you do, you get {E}{E} (two energy counters).",
        ),
        ability(
            energy(6).and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 3),
            "Pay six {E}, Sacrifice this enchantment: Draw three cards.",
        ),
    ],
    ..oracle::ERA_OF_INNOVATION
};
