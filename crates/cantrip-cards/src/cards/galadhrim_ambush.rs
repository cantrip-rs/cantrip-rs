use cantrip_api::*;
use cantrip_mechanics::{prevention, tokens};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt this turn by non-Elf creatures" (CR 615.1, 611.2a, 510.2): combat damage whose
/// source is not an Elf as the damage would be dealt - the effect changes no characteristics, so the set of sources is not
/// fixed on resolution (CR 611.2c): a creature that becomes an Elf later is exempt, one that stops being an Elf is covered, and
/// a creature that enters later is judged by what it is then. Elf is read through the words of this spell's text (CR 612).
fn combat_damage_by_a_non_elf(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    let elf = q.words(asker.source).subtype(Subtype::Elf);
    d.combat && !q.chars(d.source).has_subtype(elf)
}

/// "Create X 1/1 green Elf Warrior creature tokens, where X is the number of attacking creatures." (CR 111.1, 701.7a, 608.2h):
/// every attacking creature counted as the spell resolves (an attacker that stops being a creature leaves combat, CR 506.4),
/// whoever controls it and whatever it attacks (the ruling); the tokens
/// are made together after the count and enter untapped and not attacking (CR 508.4), so none is counted.
/// "Prevent ..." follows (CR 608.2c): creating the tokens is an event, and the prevention is the only change with none.
fn create_elf_warriors_and_prevent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| g.is_attacking(id))
        .count() as u32;
    tokens::create(g, item.controller, &tokens::ELF_WARRIOR, count)?;
    prevention::all_combat_damage_this_turn(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_elf_warriors_and_prevent),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all combat damage dealt by non-Elf creatures",
        damage: "combat damage",
        applies: combat_damage_by_a_non_elf,
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn by non-Elf creatures.")
    }],
    ..oracle::GALADHRIM_AMBUSH
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
