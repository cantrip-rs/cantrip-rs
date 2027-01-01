use cantrip_api::*;
use cantrip_mechanics::{choose, library, players, select, targets};
use cantrip_oracle as oracle;

fn artifact_or_enchantment_of_the_slots_opponent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!((t, q.slot_opponent()), (Target::Object(id), Some(opponent))
        if q.state().battlefield().contains(&id)
            && q.controller(id) == opponent
            && (q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Enchantment)))
}

const FOR_EACH_OPPONENT: TargetSpec = target(artifact_or_enchantment_of_the_slots_opponent)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Artifact or enchantment {player} controls");

/// "For each permanent chosen this way, its controller may exile it. Then if one or more of the chosen permanents are still on
/// the battlefield, you search your library for up to that many land cards, put them onto the battlefield tapped, then
/// shuffle." (CR 608.2b, 101.4, 608.2d, 701.23): the controllers decide in turn order from the ability's controller, each
/// knowing what those before chose (the ruling), and what they chose to exile leaves at once. A target no longer legal is
/// neither offered nor counted (CR 608.2b).
fn exile_or_give_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = targets::legal_objects(g, item);
    let deciding: Vec<PlayerId> = g.state().turn_order_from(item.controller).filter(|&p| chosen.iter().any(|&id| g.controller(id) == p)).collect();
    let mut exiled: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &deciding, |g, who| {
        for &permanent in chosen.iter().filter(|&&id| g.controller(id) == who).collect::<Vec<_>>() {
            let rule = select::cards(select::up_to(1)).called("permanent");
            exiled.extend(choose::select(g, who, item.object, Purpose::Exile, vec![permanent], rule)?);
        }
        Ok(())
    })?;
    g.exile_all(&exiled);
    g.end_sentence();
    let left = chosen.iter().filter(|&&id| g.state().battlefield().contains(&id)).count() as u32;
    if left > 0 {
        library::find_to_battlefield(g, item.controller, item.object, select::land_cards(select::up_to(left)), true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[FOR_EACH_OPPONENT], exile_or_give_lands), ..oracle::DISORIENTING_CHOICE };
