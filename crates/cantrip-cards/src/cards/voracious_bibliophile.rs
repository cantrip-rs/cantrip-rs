use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell with one or more targets" (CR 601.2c, 601.2i): with how many it has as it is cast, for "that many", an
/// object or player chosen for two instances of the word "target" counted for each (CR 115.9a).
fn you_cast_a_spell_with_targets(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let &Event::SpellCast { spell, player, .. } = event else { return None };
    let item = q.state().stack.iter().find(|i| i.kind == StackKind::Spell && i.object == spell)?;
    let targets = q.state().targets(item).iter().filter(|&&t| t != Target::None).count() as u32;
    (player == me.controller && targets > 0).then_some(Fired { subject: Target::Object(spell), data: [targets, 0] })
}

fn draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.data[0])
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_with_targets),
        draw_that_many,
        "Whenever you cast a spell with one or more targets, draw that many cards.",
    )],
    ..oracle::VORACIOUS_BIBLIOPHILE
};
