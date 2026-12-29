use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Put a charge counter on this artifact. Add X mana of any one color, where X is the number of charge counters on this
/// artifact." (CR 106.3, 605.1a, 608.2c): a mana ability (the ruling), so it uses no stack; the counter goes on first, and X is
/// the number then on the artifact (with what a replacement made of it).
fn charge_then_add(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    g.add_counters(asker.source, CounterKind::Charge, 1);
    g.end_sentence();
    if let Some(color) = color {
        let counters = g.obj(asker.source).counters(CounterKind::Charge);
        g.add_mana(asker.controller, color.mana(), counters as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_any_color(1).by(charge_then_add), "{T}: Put a charge counter on this artifact. Add X mana of any one color, where X is the number of charge counters on this artifact.")],
    ..oracle::EMPOWERED_AUTOGENERATOR
};
