use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an enchanted creature dies" (CR 303.4b, 603.10a): a creature that had an Aura attached as it last was on the
/// battlefield, whoever controlled either, this one included. The trigger carries the Auras its controller controlled that were
/// attached to it then (CR 608.2h), those leaving at the same time included (the ruling).
fn an_enchanted_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| {
        q.chars(old).is(CardType::Creature) && targets::is_enchanted(q, old)
    })?;
    let yours = attach::auras_attached_to(q, me.source, old).into_iter().filter(|&aura| q.controller(aura) == me.controller).count() as u32;
    Some(Fired { subject: Target::None, data: [yours, 0] })
}

/// "Draw a card for each Aura you controlled that was attached to it." (CR 121.1)
fn draw_for_each_of_those_auras(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.data[0])
}

/// Lifelink is in the content JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_enchanted_creature_dies),
        draw_for_each_of_those_auras,
        "Whenever an enchanted creature dies, draw a card for each Aura you controlled that was attached to it.",
    )],
    ..oracle::HATEFUL_EIDOLON
};
