#[macro_export]
macro_rules! Map {
    ($n:ident: $($a:path),+) => {$crate::Map!($n: $(($a), )+);};
    ($n:ident: $($a:ident),+) => {$crate::Map!($n: $(($a), )+);};
    ($n:ident: $(($($a:tt)+)),+) => {$crate::Map!($n: $(($($a)+)),+,);};
    ($n:ident: $(($($a:tt)+)),+,) => {
        #[derive(Default)]
        pub struct $n(std::collections::HashMap<std::any::TypeId, Box<dyn std::any::Any $(+$($a)+)+>>);
        impl $n {
            pub fn insert<A: std::any::Any $(+$($a)+)+>(&mut self, item: A) -> Option<A> {
                self.0.insert(std::any::TypeId::of::<A>(), Box::new(item)).map(|a| *(a as Box<dyn std::any::Any>).downcast::<A>().unwrap())
            }

            pub fn remove<A: std::any::Any $(+$($a)+)+>(&mut self) -> Option<A> {
                self.0.remove(&std::any::TypeId::of::<A>()).map(|a| *(a as Box<dyn std::any::Any>).downcast::<A>().unwrap())
            }

            pub fn get<A: std::any::Any $(+$($a)+)+>(&self) -> Option<&A> {
                self.0.get(&std::any::TypeId::of::<A>()).map(|a| (&**a as &dyn std::any::Any).downcast_ref::<A>().unwrap())
            }

            pub fn get_mut<A: std::any::Any $(+$($a)+)+>(&mut self) -> Option<&mut A> {
                self.0.get_mut(&std::any::TypeId::of::<A>()).map(|a| (&mut**a as &mut dyn std::any::Any).downcast_mut::<A>().unwrap())
            }

            pub fn get_or_default<A: std::any::Any + Default $(+$($a)+)+>(&mut self) -> &A {
                (&**self.0.entry(std::any::TypeId::of::<A>()).or_insert_with(|| Box::new(A::default())) as &dyn std::any::Any).downcast_ref::<A>().unwrap()
            }

            pub fn get_mut_or_default<A: std::any::Any + Default $(+$($a)+)+>(&mut self) -> &mut A {
                (&mut**self.0.entry(std::any::TypeId::of::<A>()).or_insert_with(|| Box::new(A::default())) as &mut dyn std::any::Any).downcast_mut::<A>().unwrap()
            }
        }
    };
}

#[cfg(test)]
mod test {
    Map!(MapAnySend: Send);
    #[test]
    fn test() {
        let mut map = MapAnySend::default();
        assert_eq!(map.insert(1), None);
        assert_eq!(map.get::<i32>(), Some(&1));
        assert_eq!(map.get_mut::<i32>(), Some(&mut 1));
        assert_eq!(map.remove::<i32>(), Some(1));
        assert_eq!(map.get_or_default::<u8>(), &0);
        assert_eq!(map.get_mut_or_default::<u8>(), &mut 0);
    }
}
