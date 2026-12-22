use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Multicolored permanent": a permanent of two or more colors (CR 105.2b).
fn multicolored_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).colors.0.count_ones() >= 2)
}

/// Pure: "Destroy target multicolored permanent."
pub static PURE: CardDef = CardDef {
    spell: spell(&[target(multicolored_permanent)], effects::destroy_first_target),
    ..oracle::PURE
};

/// "Destroy all Auras and Equipment": every one on the battlefield, attached or not, whoever controls it, at once.
fn destroy_all_auras_and_equipment(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.has_subtype(Subtype::Aura) || chars.has_subtype(Subtype::Equipment)
        })
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static SIMPLE: CardDef = CardDef { spell: spell(&[], destroy_all_auras_and_equipment), ..oracle::SIMPLE };

pub static CARD: CardDef = CardDef { split: Some((&PURE, &SIMPLE)), ..oracle::PURE_SIMPLE };

pub static EXTRA: &[&CardDef] = &[&PURE, &SIMPLE];
