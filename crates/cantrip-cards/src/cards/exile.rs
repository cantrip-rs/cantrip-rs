use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonwhite attacking creature" (CR 115.1, 506.4, 105.2): an attacking creature that is not white as the layers give it
/// now, a colorless one included; the color is a word of the asking object's text (CR 612.2). Checked again as the spell resolves
/// (CR 608.2b).
fn nonwhite_attacking_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::White)))
}

/// "Exile target nonwhite attacking creature. You gain life equal to its toughness." (CR 608.2c, 608.2h, 119.3): the creature is
/// exiled first, and its toughness is then read as it last existed on the battlefield (CR 113.7a); a toughness not above zero gains
/// nothing.
fn exile_it_and_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile(creature);
    g.end_sentence();
    effects::gain_life_equal_to_toughness_of(g, item.controller, creature)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonwhite_attacking_creature)], exile_it_and_gain_its_toughness),
    ..oracle::EXILE
};
