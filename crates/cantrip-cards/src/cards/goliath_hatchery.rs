use cantrip_api::*;
use cantrip_mechanics::{choose, select, tokens, triggers};
use cantrip_oracle as oracle;

/// The intervening "if" of Corrupted: an opponent has three or more poison counters (CR 122.1, 603.4).
fn an_opponent_has_three_poison(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| PlayerCounter::Poison.on(q.state().player(p)) >= 3)
}

/// "Choose a creature you control, then draw cards equal to its total toxic value" (CR 608.2d, 702.164b): not a target, so the
/// creature is chosen as the ability resolves (the ruling). Any creature may be chosen, one without toxic drawing nothing, and with
/// no creature nothing is drawn. `Chars::toxic` is the sum of its toxic abilities.
fn choose_a_creature_and_draw_its_toxic_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = g.permanents_of(item.controller);
    creatures.retain(|&id| g.chars(id).is(CardType::Creature));
    let one = select::Selection::new(select::exactly(1)).called("creature");
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, creatures, one)?;
    if let Some(&creature) = chosen.first() {
        g.draw(item.controller, u32::from(g.chars(creature).toxic));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_phyrexian_beasts::<2>,
            "When this enchantment enters, create two 3/3 green Phyrexian Beast creature tokens with toxic 1. (Players dealt combat damage by them also get a poison counter.)",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            choose_a_creature_and_draw_its_toxic_value,
            "Corrupted — At the beginning of your upkeep, if an opponent has three or more poison counters, choose a creature you control, then draw cards equal to its total toxic value.",
        )
        .condition(an_opponent_has_three_poison),
    ],
    ..oracle::GOLIATH_HATCHERY
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_BEAST];
