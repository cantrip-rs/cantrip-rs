use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, prevention, zone_cast_from};
use cantrip_oracle as oracle;

/// "Permanents you control gain indestructible until end of turn. If this spell was cast from exile, prevent all damage that would
/// be dealt to you this turn." (CR 702.12b, 611.2a; CR 601.2a for the zone it was cast from, CR 615.1 for the prevention). Foretell
/// {2}{W} (CR 702.143a).
fn ultimate_magic_holy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::permanents_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)?;
    g.end_sentence();
    if zone_cast_from(g, item.object) == Some(ZoneKind::Exile) {
        prevention::this_turn(g, item, Target::Player(item.controller), 0, Shield::All);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], ultimate_magic_holy),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to you this turn.")],
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{2}{W}")),
    ..oracle::ULTIMATE_MAGIC_HOLY
};
