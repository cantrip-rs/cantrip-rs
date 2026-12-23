use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a nonblack creature enters" (CR 603.6a): a creature under any player's control entering the battlefield that is not
/// black as the layers give it now, a colorless one included. The entering creature is the trigger's subject. The color is a word
/// of this enchantment's text (CR 612.2), so the check is made when the creature enters, before anything is put on the stack.
fn when_nonblack_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    if !to.is(ZoneKind::Battlefield) || !q.chars(*new).is(CardType::Creature) || q.chars(*new).colors.has(q.words(me.source).color(Color::Black)) {
        return None;
    }
    Fired::about(Target::Object(*new))
}

/// "Sacrifice this enchantment. If you do, destroy that creature" (CR 701.21a, 608.2c): the creature is destroyed only if the
/// ability's controller did sacrifice it. One that has left, or that another player controls by then, is not sacrificed.
fn sacrifice_this_then_destroy_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.sacrifice(item.controller, &[item.object]).is_empty() {
        return Ok(());
    }
    g.end_sentence();
    effects::destroy_subject(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, when_nonblack_creature_enters),
        sacrifice_this_then_destroy_that_creature,
        "When a nonblack creature enters, sacrifice this enchantment. If you do, destroy that creature.",
    )],
    ..oracle::GRAVE_PERIL
};
