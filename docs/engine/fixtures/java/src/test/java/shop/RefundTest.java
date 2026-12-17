package shop;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
class RefundTest { @Test void fullBalance() { assertEquals(10000, Refund.refund(10000,0,10000)); } }
