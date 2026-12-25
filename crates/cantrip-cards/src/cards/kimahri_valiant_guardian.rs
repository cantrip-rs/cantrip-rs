use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

const BECOME_COPY: Question = Question::new("Copy", "become a copy of that creature?", "Kimahri keeps its name, vigilance and this ability", "Become a copy", "Keep current form");

/// "Put a +1/+1 counter on Kimahri and tap target creature an opponent controls. Then you may have Kimahri become a copy of that
/// creature, except its name is Kimahri, Valiant Guardian and it has vigilance and this ability" (CR 707.9a-b, 608.2c). The copy
/// lasts (CR 611.2a), and the counters stay on it.
fn ronso_rage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    g.tap(creature);
    let exception = |copied: Copiable| copied.named("Kimahri, Valiant Guardian").with_keyword(Keyword::Vigilance).with_ability(item.ability);
    copy::this_may_become_a_copy_of(g, item, creature, exception, Duration::Indefinite, &BECOME_COPY).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        ronso_rage,
        "Ronso Rage \u{2014} At the beginning of combat on your turn, put a +1/+1 counter on Kimahri and tap target creature an opponent controls. Then you may have Kimahri become a copy of that creature, except its name is Kimahri, Valiant Guardian and it has vigilance and this ability.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::KIMAHRI_VALIANT_GUARDIAN
};
