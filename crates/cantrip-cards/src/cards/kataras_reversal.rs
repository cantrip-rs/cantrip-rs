use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter up to four target spells and/or abilities." then "Untap up to four target artifacts and/or creatures."
/// (CR 701.6, 701.26b, 608.2b): the first slot's targets still legal are countered at once (one that can't be countered
/// stays, CR 101.2), then the second slot's are untapped at once.
fn reversal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut countered: Vec<(ObjectId, usize)> = Vec::new();
    for slot in g.state().spec_targets(item, 0) {
        if !g.target_legal(item, slot) {
            continue;
        }
        let target = g.state().target(item, slot);
        let found = g.state().stack.iter().enumerate().find(|(_, i)| {
            target == if i.kind == StackKind::Spell { Target::Object(i.object) } else { Target::Ability(i.serial) }
        });
        countered.extend(found.map(|(at, i)| (i.object, at)));
    }
    g.counter_items(&countered);
    g.end_sentence();
    let untapped: Vec<ObjectId> = g.state().spec_targets(item, 1).filter_map(|slot| targets::object(g, item, slot)).collect();
    g.untap_together(&untapped);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_ABILITY.between(0, 4), targets::ARTIFACT_OR_CREATURE.between(0, 4)], reversal),
    ..oracle::KATARAS_REVERSAL
};
