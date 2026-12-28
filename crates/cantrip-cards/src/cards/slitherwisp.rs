use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast another spell that has flash" (CR 603.2, 702.8a): the spell on the stack has flash, printed or given
/// to it. A spell only cast as though it had flash has not (the ruling).
fn you_cast_another_spell_with_flash(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && *spell != me.source && q.chars(*spell).has(Keyword::Flash) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "You draw a card and each opponent loses 1 life" (CR 608.2c).
fn draw_and_each_opponent_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    effects::each_opponent_loses_1_life(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_another_spell_with_flash),
        draw_and_each_opponent_loses_1_life,
        "Whenever you cast another spell that has flash, you draw a card and each opponent loses 1 life.",
    )],
    ..oracle::SLITHERWISP
};
