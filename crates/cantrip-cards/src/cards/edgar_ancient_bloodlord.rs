use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;
/// The counter and menace apply even if the sacrificed permanent was Edgar's final companion (CR 608.2).
fn grow(g:&mut dyn Game,i:&StackItem)->Result<(),Suspend>{g.add_counters(i.object,CounterKind::PlusOne,1);cantrip_mechanics::effects::gain_until_end_of_turn(g,i.object,i.object,Keyword::Menace);Ok(())}
pub static CARD:CardDef=CardDef{abilities:&[
 // Looked back on: the other permanent's last controller and types (CR 603.10a).
 triggered(when_asked(EventMask::ZONE_CHANGE,triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_PLANESWALKER }>),|g,i|effects::gain_life(g,i,1),"Whenever another creature or planeswalker you control dies, you gain 1 life."),
 ability(cost("{2}").and(sacrifice(1,targets::filters::another_creature_or_planeswalker)),grow,"{2}, Sacrifice another creature or planeswalker: Put a +1/+1 counter on Edgar. He gains menace until end of turn.")],..oracle::EDGAR_ANCIENT_BLOODLORD};
