use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects};
use cantrip_oracle as oracle;

fn white_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

/// "Choose a color. All creatures gain protection from the chosen color until end of turn." (CR 608.2d, 611.2c, 702.16a):
/// the color is chosen as the spell resolves, and the creatures there then, whoever controls them, are the ones that gain it.
fn mantra(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    let creatures = effects::creatures_on_the_battlefield(g);
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mantra),
    // "You may exile a white card from your hand rather than pay this spell's mana cost." (CR 118.9)
    ways: &[way(exile_from_hand(1, white_card), ZoneKind::Hand, "Exile a white card from your hand")],
    ..oracle::REVERENT_MANTRA
};
