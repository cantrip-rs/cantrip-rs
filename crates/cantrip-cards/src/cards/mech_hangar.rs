use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target Vehicle" (CR 115.1, 205.3g): a permanent with the subtype, whoever controls it, creature or not.
fn vehicle(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Vehicle])
}

/// "Target Vehicle becomes an artifact creature until end of turn." (CR 301.7b, 611.2a): it keeps what else it is and its printed
/// power and toughness, and is not crewed by this.
fn the_vehicle_becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(it) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, it, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "Spend this mana only to cast a Pilot or Vehicle spell" (CR 106.6, 205.3): a spell with either subtype as cast.
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Pilot, Subtype::Vehicle]))),
            "{T}: Add one mana of any color. Spend this mana only to cast a Pilot or Vehicle spell.",
        ),
        ability(cost("{3}, {T}"), the_vehicle_becomes_a_creature, "{3}, {T}: Target Vehicle becomes an artifact creature until end of turn.")
            .targets(&[target(vehicle)]),
    ],
    ..oracle::MECH_HANGAR
};
