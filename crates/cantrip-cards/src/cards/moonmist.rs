use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_mechanics::targets::is_wolf_or_werewolf;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt this turn by creatures other than Werewolves and Wolves" (CR 615.1, 611.2c):
/// judged as the damage would be dealt (rulings 2011-09-22), so a creature that entered since is judged too.
fn by_other_than_werewolves_and_wolves(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && !is_wolf_or_werewolf(q, asker.source, d.source)
}

/// "Transform all Humans." (CR 701.27a): every Human on the battlefield as the spell resolves, whoever controls it, at once: they
/// turn over in the order their new timestamps have (CR 613.7m). Only a double-faced card transforms (CR 701.27d). Then the
/// prevention (CR 608.2c).
fn transform_humans_and_prevent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    let humans: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(human)).collect();
    for permanent in g.timestamp_order(&humans, NewTimestamp::Transformed)? {
        g.transform(permanent)?;
    }
    g.end_sentence();
    prevention::all_combat_damage_this_turn(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], transform_humans_and_prevent),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all combat damage dealt by creatures other than Werewolves and Wolves",
        damage: "combat damage",
        applies: by_other_than_werewolves_and_wolves,
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn by creatures other than Werewolves and Wolves.")
    }],
    ..oracle::MOONMIST
};
