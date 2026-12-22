use cantrip_api::*;
use cantrip_mechanics::chosen_type::{add_chosen_type, enters_choosing_a_creature_type, your_creatures_spells_and_cards};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Slivers you control and nontoken creatures you control are the chosen type ... The same is true for creature spells you control
/// and creature cards you own that aren't on the battlefield." (CR 205.3m, 611.3a, 613.1d). On the battlefield: a Sliver you
/// control, a token or a noncreature one too, its type read through this card's text (CR 612.2), and a nontoken creature you
/// control. Everywhere else: Arcane Adaptation's clause.
fn chosen_type_for_slivers_and_nontoken_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let o = q.state().obj(affected);
    if o.zone.kind() != ZoneKind::Battlefield {
        return your_creatures_spells_and_cards(q, source, affected, so_far);
    }
    o.controller == q.state().obj(source).controller
        && (so_far.has_subtype(q.words(source).subtype(Subtype::Sliver)) || (so_far.is(CardType::Creature) && !o.token))
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(
        Layer::Type,
        chosen_type_for_slivers_and_nontoken_creatures,
        add_chosen_type,
        "Slivers you control and nontoken creatures you control are the chosen type in addition to their other creature types. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.",
    )
    .everywhere()],
    abilities: &[ability(cost("{3}").and(TAP), tokens::create_a_sliver, "{3}, {T}: Create a 1/1 colorless Sliver creature token.")],
    ..oracle::RUKARUMEL_BIOLOGIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::SLIVER];
