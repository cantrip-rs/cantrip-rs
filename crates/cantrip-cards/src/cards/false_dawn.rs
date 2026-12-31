use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Colored mana a spell or ability you control would add (CR 105.4, 106.4): white mana is colored mana too, so the effect applies to
/// it as well and has its one opportunity (CR 614.5).
fn you_would_add_colored_mana(_: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ManaProduction(m) if m.player == asker.controller && Color::ALL.iter().any(|c| m.mana.get(c.mana()) > 0))
}

/// "Add that much white mana": the colored mana becomes white, colorless mana stays. The color is the one the spell's text named as it
/// resolved, kept as the effect's number.
fn white_instead(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    let Proposal::ManaProduction(m) = proposal else { return };
    let colored = Color::ALL.iter().map(|c| std::mem::take(&mut m.mana.0[c.mana() as usize])).sum::<u32>();
    m.mana.0[q.replacement_value() as usize] += colored;
}

fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let white = g.words(item.object).color(Color::White).mana();
    let instead = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: white as u32, player: Some(item.controller) };
    g.add_player_effect(item.controller, item.object, instead, Duration::EndOfTurn);
    g.end_sentence();
    g.add_player_effect(item.controller, item.object, EffectKind::SpendAsAnyColor(white), Duration::EndOfTurn);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], resolve),
    granted_replacements: &[granted_replacement(ReplacementKind::ManaProduction, you_would_add_colored_mana, white_instead, "adds that much white mana instead of colored mana")
        .of_any_mana()
        .text("Until end of turn, spells and abilities you control that would add colored mana instead add that much white mana.")],
    ..oracle::FALSE_DAWN
};
