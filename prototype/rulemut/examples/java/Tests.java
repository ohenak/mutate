public class Tests {
    public static void main(String[] args) {
        if (Refund.refund(10000, 0, 10000) != 10000) throw new AssertionError();
    }
}
