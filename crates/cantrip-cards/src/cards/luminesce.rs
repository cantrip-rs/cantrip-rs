use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage from a black or a red source (CR 615.1, 105.2): read as the damage would be dealt, the
/// colors through the spell's words (CR 612).
fn from_black_or_red_source(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    let (colors, words) = (q.damage_source_chars(d.source).colors, q.words(asker.source));
    colors.has(words.color(Color::Black)) || colors.has(words.color(Color::Red))
}

const DAMAGE_FROM_BLACK_OR_RED: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents damage from black and red sources",
    damage: "damage",
    of_it: None,
    applies: from_black_or_red_source,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that black sources and red sources would deal this turn.",
};

fn prevent_black_and_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_black_and_red),
    granted_preventions: &[DAMAGE_FROM_BLACK_OR_RED],
    ..oracle::LUMINESCE
};
