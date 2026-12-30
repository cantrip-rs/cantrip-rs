use cantrip_api::*;
use cantrip_mechanics::{affinity, attach, choose, select, tokens};
use cantrip_oracle as oracle;

/// "Create five 2/2 red Rebel creature tokens. They gain haste until end of turn. For each of those tokens, you may attach an
/// Equipment you control to it" (CR 111.1, 611.2a, 701.3a): which Equipment goes to each token is chosen first, one Equipment for one
/// token at most, and then all of them become attached at once (the 2023-02-04 ruling).
fn five_rebels_with_haste_then_may_equip_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &tokens::REBEL, 5)?;
    instruction(g, |g| {
        for &token in &made {
            g.add_effect(item.object, token, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
        }
    });
    let mut equipment = attach::equipment_controlled(g, item.controller);
    let mut attaching: Vec<(ObjectId, ObjectId)> = Vec::new();
    for &token in &made {
        let one = select::cards(select::up_to(1)).called("Equipment");
        if let Some(&chosen) = choose::select(g, item.controller, item.object, Purpose::Attach, equipment.clone(), one)?.first() {
            equipment.retain(|&other| other != chosen);
            attaching.push((chosen, token));
        }
    }
    g.attach_all(&attaching);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_equipment],
    spell: spell(&[], five_rebels_with_haste_then_may_equip_each),
    ..oracle::GOLDWARDENS_GAMBIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::REBEL];
