use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "For each Aura and Equipment you control, you may attach it to a creature you control." (CR 701.3a, 608.2d): the Auras and
/// Equipment are those its controller controls as it resolves. Each is asked about only when a creature the controller controls
/// is a legal host for it (CR 701.3b): the controller chooses that creature, or leaves it where it is. All the choices are made
/// first, seeing the same creatures, and then everything chosen becomes attached at once, those that go to one creature in the
/// order of their new timestamps (CR 613.7m).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (attachments, creatures): (Vec<ObjectId>, Vec<ObjectId>) = {
        let yours = g.permanents_of(you);
        let of = |test: &dyn Fn(&Chars) -> bool| yours.iter().copied().filter(|&id| test(&g.chars(id))).collect();
        (of(&|c| c.has_subtype(Subtype::Aura) || c.has_subtype(Subtype::Equipment)), of(&|c| c.is(CardType::Creature)))
    };
    let mut chosen: Vec<(ObjectId, ObjectId)> = Vec::new();
    for attachment in attachments {
        let hosts: Vec<ObjectId> = creatures.iter().copied().filter(|&host| g.can_attach(attachment, host)).collect();
        if hosts.is_empty() || !effects::ask_may(g, you, attachment, Purpose::Attach)? {
            continue;
        }
        if let Some(&host) = choose::select(g, you, item.object, Purpose::Attach, hosts, select::creature_permanents(select::exactly(1)))?.first() {
            chosen.push((attachment, host));
        }
    }
    let mut attaching: Vec<(ObjectId, ObjectId)> = Vec::new();
    for host in creatures {
        let to_host: Vec<ObjectId> = chosen.iter().filter(|&&(_, h)| h == host).map(|&(attachment, _)| attachment).collect();
        attaching.extend(g.timestamp_order(&to_host, NewTimestamp::Attached(host))?.into_iter().map(|attachment| (attachment, host)));
    }
    instruction(g, |g| {
        for (attachment, host) in attaching {
            g.attach(attachment, host);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[], effect),
    ..oracle::INVENTORY_MANAGEMENT
};
