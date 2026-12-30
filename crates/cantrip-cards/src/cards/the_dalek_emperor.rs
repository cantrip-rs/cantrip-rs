use cantrip_api::*;
use cantrip_mechanics::{affinity, lands, statics, tokens, triggers, villainous};
use cantrip_oracle as oracle;

/// The two options of the villainous choice, as the player facing it reads them (`labels`).
const SACRIFICE: u8 = 0;
const ITS_CONTROLLER_CREATES: u8 = 1;

/// "Each opponent faces a villainous choice" (CR 701.55a, 701.55d): in turn order, each choice carried out before the next opponent faces
/// theirs. An opponent with no creature may choose to sacrifice one all the same, and nothing happens (CR 701.55b).
fn each_opponent_faces_the_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let facing: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let card = item.ability.card;
    let options = [Label::Card(card, SACRIFICE), Label::Card(card, ITS_CONTROLLER_CREATES)];
    villainous::each_faces_a_choice(g, item, &facing, options, |g, player, chosen| {
        if chosen == SACRIFICE {
            cantrip_mechanics::sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature))?;
        } else {
            tokens::create(g, item.controller, &tokens::DALEK, 1)?;
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_creature_type::<{ lands::sub(Subtype::Dalek) }>],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dalek) }>,
        statics::have_haste,
        "Other Daleks you control have haste.",
    )],
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        each_opponent_faces_the_choice,
        "At the beginning of combat on your turn, each opponent faces a villainous choice \u{2014} That player sacrifices a creature of their choice, or you create a 3/3 black Dalek artifact creature token with menace.",
    )],
    labels: &["You sacrifice a creature", "The ability's controller creates a 3/3 token with menace"],
    ..oracle::THE_DALEK_EMPEROR
};

pub static EXTRA: &[&CardDef] = &[&tokens::DALEK];
