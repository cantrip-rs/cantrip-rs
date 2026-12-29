use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, effects, lands, select, targets, triggers};
use cantrip_oracle as oracle;

/// "An Elf or Tyvar card" (CR 109.2a): a card with the creature type Elf (CR 205.3m) or the planeswalker type Tyvar (CR 205.3j).
const ELF_OR_TYVAR_CARD: select::Part = select::subtype_card_of_either::<{ lands::sub(Subtype::Elf) }, { lands::sub(Subtype::Tyvar) }>();

/// "I \u{2014} Mill three cards. You may put an Elf or Tyvar card from your graveyard onto the battlefield." (CR 701.17a, 608.2d):
/// the card may be one of the cards just milled or one already there (ruling 2021-02-05), and the controller may choose none.
fn mill_three_then_may_put_elf_or_tyvar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 3);
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(item.controller).collect();
    let rule = select::cards(select::up_to(1)).with(ELF_OR_TYVAR_CARD).called("Elf or Tyvar card");
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, graveyard, rule)?;
    let entering: Vec<(ObjectId, PlayerId, bool, PlayerId)> = chosen.into_iter().map(|card| (card, item.controller, false, item.controller)).collect();
    g.put_all_onto_battlefield_by(&entering, &[])?;
    Ok(())
}

/// III: sets up the delayed ability, which lasts for the rest of this turn (CR 603.7b).
fn whenever_an_elf_attacks_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, mill_three_then_may_put_elf_or_tyvar, "I \u{2014} Mill three cards. You may put an Elf or Tyvar card from your graveyard onto the battlefield."),
        chapter(
            2,
            effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
            "II \u{2014} Put a +1/+1 counter on each Elf you control.",
        ),
        chapter(3, whenever_an_elf_attacks_this_turn, "III \u{2014} Whenever an Elf you control attacks this turn, target creature an opponent controls gets -1/-1 until end of turn."),
    ],
    delayed: &[triggered(
        // An Elf that came under your control after chapter III resolved counts too (ruling 2021-02-05).
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Elf) }>),
        effects::target_creature_gets::<-1, -1>,
        "Whenever an Elf you control attacks this turn, target creature an opponent controls gets -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::HARALD_UNITES_THE_ELVES
};
