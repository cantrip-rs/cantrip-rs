use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If this creature would deal combat damage to a creature" (CR 615.1, 510.2): of more than none, as damage already
/// prevented is no damage it would deal.
fn combat_damage_by_this_to_a_creature(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.combat && d.amount > 0 && d.source == asker.source && matches!(d.target, Target::Object(id) if q.chars(id).is(CardType::Creature))
}

/// "... and that creature's owner shuffles it into their library" (CR 615.5, 701.24a): each creature it would have dealt the damage to,
/// into its owner's library whoever controls it, even where the damage can't be prevented and is dealt (CR 615.12).
fn owners_shuffle_them_in(g: &mut dyn Game, _: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let creatures: Vec<ObjectId> = damage
        .iter()
        .filter_map(|r| match r.before {
            Proposal::Damage(DamageEvent { target: Target::Object(id), .. }) => Some(id),
            _ => None,
        })
        .collect();
    g.put_into_library(&creatures, LibraryPlace::ShuffledIn);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        effects::this_isnt_a_creature_until_end_of_turn,
        "Whenever an opponent casts a creature spell, this creature isn't a creature until end of turn.",
    )],
    preventions: &[PreventionDef {
        hint: "prevents its combat damage to a creature, and that creature's owner shuffles it into their library",
        applies: combat_damage_by_this_to_a_creature,
        amount: PreventionAmount::All,
        then: Some(owners_shuffle_them_in),
    }],
    ..oracle::WEEPING_ANGEL
};
