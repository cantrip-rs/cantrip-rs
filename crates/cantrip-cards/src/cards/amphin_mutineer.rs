use cantrip_api::*;
use cantrip_mechanics::{encore, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile up to one target non-Salamander creature. That creature's controller creates a 4/3 blue Salamander Warrior creature token"
/// (CR 701.13, 111.1, 608.2h): the controller is the one the creature had as the ability resolves, before the exile (last known
/// information). Nothing happens when no creature was chosen or the target is no longer legal.
fn exile_and_give_its_controller_a_salamander(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.exile(creature);
    tokens::create(g, controller, &tokens::SALAMANDER_WARRIOR, 1).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_and_give_its_controller_a_salamander,
            "When this creature enters, exile up to one target non-Salamander creature. That creature's controller creates a 4/3 blue Salamander Warrior creature token.",
        )
        .targets(&[up_to_one(targets::creature_not_of_subtype::<{ lands::sub(Subtype::Salamander) }>)]),
        encore::ability(
            mana("{4}{U}{U}"),
            "Encore {4}{U}{U} ({4}{U}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::AMPHIN_MUTINEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SALAMANDER_WARRIOR];
