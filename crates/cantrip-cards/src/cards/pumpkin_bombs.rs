use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Draw three cards, then put a fuse counter on this artifact. It deals damage equal to the number of fuse counters on it to target
/// opponent. They gain control of this artifact." (CR 121.1, 122.6, 120.3, 613.1b): an artifact that has left gets no counter, deals
/// damage for the fuse counters it last had (CR 608.2h, its ruling) and goes to nobody (CR 400.7). The control change has no end
/// (CR 611.2a). With the opponent no longer a legal target none of it happens (CR 608.2b).
fn draw_light_the_fuse_and_pass_it_on(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(item.controller, 3);
    g.add_counters(item.object, CounterKind::Fuse, 1);
    g.end_sentence();
    let fuses = g.obj(item.object).counters(CounterKind::Fuse);
    g.damage(item.object, Target::Player(opponent), fuses as u32);
    g.end_sentence();
    g.gain_control(item.object, item.object, opponent, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(discard_cards(2)),
        draw_light_the_fuse_and_pass_it_on,
        "{T}, Discard two cards: Draw three cards, then put a fuse counter on this artifact. It deals damage equal to the number of fuse counters on it to target opponent. They gain control of this artifact.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::PUMPKIN_BOMBS
};
