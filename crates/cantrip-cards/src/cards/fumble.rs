use cantrip_api::*;
use cantrip_mechanics::{attach, choose, select, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Gain control of all Auras and Equipment that were attached to it, then attach them to
/// another creature." (CR 303.4j, 608.2c-d, 611.2a, 701.3a): one creature, anyone's, that every one of them can legally be attached to
/// under your control, chosen as you attach them and not targeted. If there is one, you must (the rulings); if there is none, they
/// all stay unattached, and the Auras are put into their owners' graveyards next (CR 704.5m).
fn fumble(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut attachments = attach::auras_attached_to(g, item.object, creature);
    for equipment in attach::equipment_attached_to(g, creature) {
        if !attachments.contains(&equipment) {
            attachments.push(equipment);
        }
    }
    g.return_to_hand(&[creature]);
    g.end_sentence();
    let yours = g.gain_control_of_all(item.object, &attachments, item.controller, Duration::Indefinite);
    if yours.is_empty() {
        return Ok(());
    }
    let hosts: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != creature && g.chars(id).is(CardType::Creature) && yours.iter().all(|&attachment| g.can_attach_to(attachment, id)))
        .collect();
    let chosen = choose::select(g, item.controller, item.object, Purpose::Attach, hosts, select::cards(select::as_many_as_can(1)).with(select::CREATURE).called("creature"))?;
    if let Some(&host) = chosen.first() {
        attach::attach_together(g, &yours, host)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], fumble),
    ..oracle::FUMBLE
};
