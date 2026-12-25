use cantrip_api::*;
use cantrip_mechanics::{effects, redirection, targets};
use cantrip_oracle as oracle;

/// The redirection, then "Draw a card.", which happens even where one of the targets is no longer legal (CR 608.2b).
fn carom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    redirection::next_damage_to_first_target_is_dealt_to_second(g, item, 1);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], carom),
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 1 damage that would be dealt to target creature this turn is dealt to another target creature instead.")],
    ..oracle::CAROM
};
